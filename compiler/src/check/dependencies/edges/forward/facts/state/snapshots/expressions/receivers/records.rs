use super::super::super::capture::tests::{capture, capture_without_binary};
use super::*;

#[test]
pub(crate) fn record_receiver_reads_keep_the_original_primary_across_writes() {
    for (first, next, domain) in [
        (
            "7",
            "9",
            Domain::integer(7, &mut Flow::new(), Span::default()).unwrap(),
        ),
        ("true", "false", Domain::boolean(true)),
        ("null", "null", Domain::NULL),
    ] {
        let code = format!(
            "n:={first};r:{{->n;->tag:false}};copy:((r));n={next};out:copy.{{n={next};$;->3;->mark:true}}"
        );
        let (checker, _, _, snapshots) = capture(&code);
        let op = checker.dispatch_ops.values().next().unwrap();
        let read = checker
            .local_reads
            .iter()
            .find(|(_, read)| read.local == op.local)
            .unwrap()
            .0;
        let (block, fact) = &snapshots.records[read];
        let (original, input) = &snapshots.records[&op.input];
        let value = fact.value.as_ref().unwrap();
        assert_eq!(block, original);
        assert_eq!(value.domain, domain);
        assert!(value.origin.is_some());
        assert_eq!(value.origin, input.value.as_ref().unwrap().origin);
        assert_eq!((value.local, value.version), (None, None));
        assert!(!snapshots.expressions.contains_key(read));
    }
}

#[test]
pub(crate) fn record_receiver_reads_use_the_nearest_record_of_the_same_layout() {
    let code =
        "a:{->7;->tag:false};b:{->13;->tag:true};a.{b.{$;->2;->mark:true};$;->3;->mark:false}";
    let (mut checker, _, _, snapshots) = capture(code);
    assert_eq!(checker.dispatch_ops.len(), 2);
    let mut domains = Vec::new();
    for op in checker.dispatch_ops.values() {
        let read = checker
            .local_reads
            .iter()
            .find(|(_, read)| read.local == op.local)
            .unwrap()
            .0;
        let (block, fact) = &snapshots.records[read];
        let (original, input) = &snapshots.records[&op.input];
        assert_eq!(block, original);
        let value = fact.value.as_ref().unwrap();
        assert_eq!(value.origin, input.value.as_ref().unwrap().origin);
        domains.push(value.domain.clone());
    }
    for number in [7, 13] {
        assert!(
            domains.contains(&Domain::integer(number, &mut checker.flow, Span::default()).unwrap())
        );
    }
}

#[test]
pub(crate) fn record_receiver_reads_before_a_stop_keep_only_the_reached_history() {
    let code = "d:@\"debug\";f:(flag<boolean>){n:=7;r:{->n;->tag:false};|flag|r.{n=9;$;d.panic(\"stop\");$};n}";
    let (mut checker, _, _, snapshots) = capture(code);
    let (&dispatch, op) = checker.dispatch_ops.first_key_value().unwrap();
    let mut reads: Vec<_> = checker
        .local_reads
        .iter()
        .filter(|(_, read)| read.local == op.local)
        .map(|(&id, _)| id)
        .collect();
    reads.sort_by_key(|&id| checker.points[id].span.start);
    assert_eq!(reads.len(), 2);
    let value = snapshots.records[&reads[0]].1.value.as_ref().unwrap();
    assert_eq!(
        value.domain,
        Domain::integer(7, &mut checker.flow, Span::default()).unwrap()
    );
    assert!(!snapshots.records.contains_key(&reads[1]));
    assert!(!snapshots.records.contains_key(&dispatch));
}

#[test]
pub(crate) fn record_receiver_reads_leave_missing_storage_unavailable() {
    let (checker, _, _, snapshots) =
        capture_without_binary("r:{->7;->tag:false};r.{1*3;$;->3;->mark:true}", "*");
    let op = checker.dispatch_ops.values().next().unwrap();
    let read = checker
        .local_reads
        .iter()
        .find(|(_, read)| read.local == op.local)
        .unwrap()
        .0;
    assert!(snapshots.records[read].1.value.is_none());
    assert!(!snapshots.expressions.contains_key(read));
}

#[test]
pub(crate) fn record_receiver_projections_retain_saved_primaries_through_local_copies_and_results()
{
    for (first, next, ty) in [
        ("7", "9", "int32"),
        ("true", "false", "boolean"),
        ("null", "null", "uint8"),
    ] {
        let primary = if first == "null" { "null" } else { ty };
        let code = format!(
            "n:={first};r:{{->n;->tag:true}};n={next};out:r.{{n={next};alias:(($));v<{ty}><null>:alias;saved<{primary}>:$;->saved;->tag:false}}"
        );
        let (checker, _, _, snapshots) = capture(&code);
        let (&point, op) = checker.dispatch_ops.first_key_value().unwrap();
        let (block, input) = &snapshots.records[&op.input];
        let saved = input.value.as_ref().unwrap();
        let result = snapshots.records[&point].1.value.as_ref().unwrap();
        assert_eq!(result.domain, saved.domain);
        assert_eq!(result.origin, saved.origin);
        assert!(result.origin.is_some());
        let mut count = 0;
        for (&id, coercion) in checker.coercions.iter().filter(|(_, op)| op.primary) {
            let projection = Port::Projection { point: id, step: 0 };
            let fact = snapshots.projections[&projection].value.as_ref().unwrap();
            assert_eq!(fact.origin, saved.origin);
            assert_eq!(fact.domain, saved.domain);
            assert_eq!((fact.local, fact.version), (None, None));
            assert_eq!(snapshots.expressions[&id].value.as_ref().unwrap(), fact);
            assert_eq!(snapshots.records[&coercion.input].0, *block);
            count += 1;
        }
        assert_eq!(count, 2);
    }
}

#[test]
pub(crate) fn nested_dispatch_on_a_record_receiver_projects_the_enclosing_saved_record() {
    let code = "x:=7;r:x.{->$;->tag:true};x=9;out:r.{inner:$.{v<int32>:$;->v;->tag:false};w<int32>:inner;->w;->tag:true};maybe<int32><null>:out";
    let (mut checker, _, _, snapshots) = capture(code);
    assert_eq!(checker.dispatch_ops.len(), 3);
    let seven = Domain::integer(7, &mut checker.flow, Span::default()).unwrap();
    for point in checker.dispatch_ops.keys() {
        let value = snapshots.records[point].1.value.as_ref().unwrap();
        assert_eq!(value.domain, seven);
    }
    for (&id, _) in checker.coercions.iter().filter(|(_, op)| op.primary) {
        assert_eq!(
            snapshots.expressions[&id].value.as_ref().unwrap().domain,
            seven
        );
    }
}

#[test]
pub(crate) fn record_receiver_dispatch_returns_scalar_and_nullable_emissions() {
    for (first, next, target) in [
        ("7", "9", "<int32>"),
        ("7", "9", "<int32><null>"),
        ("false", "true", "<boolean>"),
        ("null", "null", "<uint64><null>"),
    ] {
        let code = format!(
            "n:={first};r:{{->n;->tag:false}};out{target}:r.{{n={next};v{target}:$;->v}};out"
        );
        let (checker, _, _, snapshots) = capture(&code);
        let (&id, op) = checker.dispatch_ops.first_key_value().unwrap();
        let saved = snapshots.records[&op.input].1.value.as_ref().unwrap();
        let value = snapshots.expressions[&id].value.as_ref().unwrap();
        assert_eq!(value.domain, saved.domain);
        assert_eq!(value.origin, saved.origin);
        assert!(value.origin.is_some());
        assert!(!snapshots.records.contains_key(&id));
    }
}

#[test]
pub(crate) fn record_receiver_dispatch_requires_body_completion_to_return_a_scalar() {
    let code = "r:{->7;->tag:true};out:r.{v<int32>:$;->v;1*3}";
    let (checker, _, _, snapshots) = capture_without_binary(code, "*");
    let point = checker.dispatch_ops.first_key_value().unwrap().0;
    assert!(snapshots.expressions[point].value.is_none());

    let code = "d:@\"debug\";f:(flag<boolean>){r:{->7;->tag:true};|flag|r.{v<int32>:$;d.panic(\"stop\")};0}";
    let (mut checker, _, _, snapshots) = capture(code);
    let point = checker.dispatch_ops.first_key_value().unwrap().0;
    assert!(!snapshots.expressions.contains_key(point));
    let (&conversion, _) = checker.coercions.iter().find(|(_, op)| op.primary).unwrap();
    let saved = snapshots.expressions[&conversion].value.as_ref().unwrap();
    assert_eq!(
        saved.domain,
        Domain::integer(7, &mut checker.flow, Span::default()).unwrap()
    );
}
