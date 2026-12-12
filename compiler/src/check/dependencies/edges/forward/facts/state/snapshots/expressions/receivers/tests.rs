use super::super::super::capture::tests::{capture, capture_without_binary};
use super::*;

#[test]
pub(crate) fn immutable_record_receivers_can_return_an_independent_primary() {
    let (mut checker, _, _, snapshots) =
        capture("n:=7;r:{->n;->tag:true};n=9;out:r.{->3;->mark:false}");
    let (&dispatch, op) = checker.dispatch_ops.first_key_value().unwrap();
    let (block, fact) = snapshots
        .records
        .get(&dispatch)
        .expect("record-receiver dispatch result");
    assert_eq!(*block, op.block);
    let value = fact.value.as_ref().unwrap();
    let input = snapshots.records[&op.input].1.value.as_ref().unwrap();
    assert_eq!(
        input.domain,
        Domain::integer(7, &mut checker.flow, Span::default()).unwrap()
    );
    assert_eq!(
        value.domain,
        Domain::integer(3, &mut checker.flow, Span::default()).unwrap()
    );
    assert_ne!(input.origin, value.origin);
}

#[test]
pub(crate) fn dispatch_receiver_reads_preserve_initial_values_after_source_writes() {
    let seven = Domain::integer(7, &mut Flow::new(), Span::default()).unwrap();
    for (first, next, expected) in [
        ("7", "9", seven),
        ("true", "false", Domain::boolean(true)),
        ("null", "null", Domain::NULL),
    ] {
        let source = format!("n:={first};r:n.{{n={next};->$;->tag:true}}");
        let (checker, _, _, snapshots) = capture(&source);
        let (&dispatch, op) = checker.dispatch_ops.first_key_value().unwrap();
        let input = snapshots.expressions[&op.input].value.as_ref().unwrap();
        let read = checker
            .local_reads
            .iter()
            .find(|(_, read)| read.local == op.local)
            .unwrap()
            .0;
        let value = snapshots.expressions[read].value.as_ref().unwrap();
        assert_eq!(value.domain, expected);
        assert_eq!(value.origin, input.origin);
        assert!(value.origin.is_some());
        assert_eq!((value.local, value.version), (None, None));
        assert_eq!(snapshots.records[&dispatch].1.value.as_ref(), Some(value));
    }
}

#[test]
pub(crate) fn dispatch_receiver_reads_use_the_nearest_initialized_receiver() {
    let (checker, _, _, snapshots) = capture("r:3.{8.{->$;->tag:false};->$;->tag:true}");
    assert_eq!(checker.dispatch_ops.len(), 2);
    for (&point, op) in &checker.dispatch_ops {
        let input = snapshots.expressions[&op.input].value.as_ref().unwrap();
        let value = snapshots.records[&point].1.value.as_ref().unwrap();
        assert!(input.origin.is_some());
        assert_eq!(value.origin, input.origin);
        assert_eq!(value.domain, input.domain);
    }
}

#[test]
pub(crate) fn dispatch_receiver_reads_require_a_saved_input_and_current_storage() {
    for source in ["r:(1*3).{->$;->tag:true}", "r:3.{1*3;->$;->tag:true}"] {
        let (checker, _, _, snapshots) = capture_without_binary(source, "*");
        let (&point, op) = checker.dispatch_ops.first_key_value().unwrap();
        let read = checker
            .local_reads
            .iter()
            .find(|(_, read)| read.local == op.local)
            .unwrap()
            .0;
        assert!(snapshots.expressions[read].value.is_none(), "{source}");
        assert!(snapshots.records[&point].1.value.is_none());
    }
}

#[test]
pub(crate) fn dispatch_primary_conversions_keep_direct_and_stored_receiver_values() {
    let seven = Domain::integer(7, &mut Flow::new(), Span::default()).unwrap();
    for (target, first, next, expected) in [
        ("int32", "7", "9", seven),
        ("boolean", "true", "false", Domain::boolean(true)),
        ("int64", "null", "null", Domain::NULL),
    ] {
        for (record, input) in [
            (
                "",
                "(n.{n=NEXT;->$;->tag:false}~<{-><PRIMARY>;tag<boolean>}>)",
            ),
            ("r:n.{n=NEXT;->$;->tag:false};copy:((r));", "copy"),
        ] {
            let primary = if first == "null" { "null" } else { target };
            let source = format!("n:={first};{record}v<{target}><null>:{input};v")
                .replace("NEXT", next)
                .replace("PRIMARY", primary);
            let (checker, _, _, snapshots) = capture(&source);
            let (&point, _) = checker.coercions.iter().find(|(_, op)| op.primary).unwrap();
            let (&dispatch, op) = checker.dispatch_ops.first_key_value().unwrap();
            let init = snapshots.expressions[&op.input].value.as_ref().unwrap();
            let value = snapshots.expressions[&point].value.as_ref().unwrap();
            assert_eq!(value.domain, expected);
            assert_eq!(value.origin, init.origin);
            assert!(value.origin.is_some());
            assert_eq!((value.local, value.version), (None, None));
            assert_eq!(
                snapshots.records[&dispatch].1.value.as_ref().unwrap(),
                value
            );
        }
    }
}

#[test]
pub(crate) fn dispatch_primary_forwarding_uses_the_emission_and_keeps_call_results_declared() {
    let (mut checker, _, _, snapshots) =
        capture("take<int32>:(n<int32>){->5};x:=7;r:x.{->3;->tag:false;x=9};copy:r;take(copy)");
    let call = checker.invocations.values().next().unwrap();
    let arg = snapshots.expressions[&call.args[0]].value.as_ref().unwrap();
    let result = snapshots.expressions[&call.point].value.as_ref().unwrap();
    let op = checker.dispatch_ops.values().next().unwrap();
    assert_eq!(
        arg.domain,
        Domain::integer(3, &mut checker.flow, Span::default()).unwrap()
    );
    assert_ne!(
        arg.origin,
        snapshots.expressions[&op.input]
            .value
            .as_ref()
            .unwrap()
            .origin
    );
    assert_ne!(arg.domain, result.domain);
}
