use super::super::super::capture::tests::capture;
use super::*;

#[test]
pub(crate) fn primitive_dispatch_results_keep_the_receiver_saved_before_a_write() {
    let (mut checker, _, _, snapshots) = capture("n:=7;v<int32>:n.{n=9;->$;n=11};v");
    let (&point, op) = checker.dispatch_ops.first_key_value().unwrap();
    let result = snapshots
        .expressions
        .get(&point)
        .expect("direct scalar dispatch result")
        .value
        .as_ref()
        .unwrap();
    let input = snapshots.expressions[&op.input].value.as_ref().unwrap();
    assert_eq!(
        result.domain,
        Domain::integer(7, &mut checker.flow, Span::default()).unwrap()
    );
    assert!(input.origin.is_some());
    assert_eq!(result.origin, input.origin);
    assert_eq!((result.local, result.version), (None, None));
    assert!(!snapshots.records.contains_key(&point));
}

#[test]
pub(crate) fn primitive_dispatch_results_keep_non_null_values_in_nullable_slots() {
    for (ty, literal) in [
        ("boolean", "false"),
        ("int8", "-128"),
        ("uint8", "255"),
        ("int16", "-32768"),
        ("uint16", "65535"),
        ("int32", "-2147483648"),
        ("uint32", "4294967295"),
        ("int64", "-9223372036854775808"),
        ("uint64", "18446744073709551615"),
    ] {
        let code = format!("n<{ty}>:{literal};out<{ty}><null>:n.{{->$}};copy:out;copy");
        let (checker, _, _, snapshots) = capture(&code);
        let (&point, op) = checker.dispatch_ops.first_key_value().unwrap();
        let saved = snapshots.expressions[&op.input].value.as_ref().unwrap();
        let value = snapshots.expressions[&point].value.as_ref().unwrap();
        assert_eq!(value.domain, saved.domain, "{ty}");
        assert!(!value.domain.null);
        assert!(value.origin.is_some());
        assert_eq!(value.origin, saved.origin);
        let read = checker
            .local_reads
            .iter()
            .find(|(_, read)| read.span.start == code.rfind("copy").unwrap())
            .unwrap()
            .0;
        let copied = snapshots.expressions[read].value.as_ref().unwrap();
        assert_eq!(copied.domain, value.domain);
        assert_eq!(copied.origin, value.origin);
    }
}

#[test]
pub(crate) fn primitive_dispatch_results_use_the_body_emission_independently_of_the_receiver() {
    let (checker, _, _, snapshots) = capture("n:=true;out<int32><null>:n.{n=false;->null};out");
    let (&point, op) = checker.dispatch_ops.first_key_value().unwrap();
    let input = snapshots.expressions[&op.input].value.as_ref().unwrap();
    let result = snapshots.expressions[&point].value.as_ref().unwrap();
    assert_eq!(input.domain, Domain::boolean(true));
    assert_eq!(result.domain, Domain::NULL);
    assert_ne!(result.origin, input.origin);
}
