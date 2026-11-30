use super::super::super::capture::tests::capture;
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
    let (checker, _, _, snapshots) = capture("r:{->7;->tag:false};r.{1+2;$;->3;->mark:true}");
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
