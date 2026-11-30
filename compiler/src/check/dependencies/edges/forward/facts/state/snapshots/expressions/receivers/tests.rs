use super::super::super::capture::tests::capture;
use super::*;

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
    for source in ["r:(1+2).{->$;->tag:true}", "r:3.{1+2;->$;->tag:true}"] {
        let (checker, _, _, snapshots) = capture(source);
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
