use super::super::super::capture::tests::{capture, capture_without_binary};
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

#[test]
pub(crate) fn empty_dispatch_results_have_their_own_implicit_null_origin() {
    for code in ["out:true.{}", "out<int32><null>:7.{}", "out:null.{}"] {
        let (checker, _, _, snapshots) = capture(code);
        let (&point, op) = checker.dispatch_ops.first_key_value().unwrap();
        let value = snapshots
            .expressions
            .get(&point)
            .expect("empty dispatch result")
            .value
            .as_ref()
            .unwrap();
        assert_eq!(value.domain, Domain::NULL);
        assert_eq!(value.origin, Some(Origin::Expression(op.owner, point)));
        assert!(!value.control);
        assert_eq!((value.local, value.version), (None, None));
    }
}

#[test]
pub(crate) fn conditional_dispatch_emissions_join_the_saved_value_with_null() {
    let mut flow = Flow::new();
    let seven = Domain::integer(7, &mut flow, Span::default()).unwrap();
    let joined = seven
        .join(&Domain::NULL, &mut flow, Span::default())
        .unwrap();
    for (guard, expected) in [("true", seven), ("false", Domain::NULL), ("flag", joined)] {
        let code = format!("f:(flag<boolean>){{n:=7;out<int32><null>:n.{{|{guard}|->$;n=9}};out}}");
        let (checker, _, _, snapshots) = capture(&code);
        let (&point, op) = checker.dispatch_ops.first_key_value().unwrap();
        let value = snapshots.expressions[&point].value.as_ref().unwrap();
        assert_eq!(value.domain, expected, "{guard}");
        let origin = match guard {
            "true" => {
                snapshots.expressions[&op.input]
                    .value
                    .as_ref()
                    .unwrap()
                    .origin
            }
            "false" => Some(Origin::Expression(op.owner, point)),
            _ => None,
        };
        assert_eq!(value.origin, origin);
    }
}

#[test]
pub(crate) fn primitive_dispatch_results_distinguish_unknown_completion_from_implicit_null() {
    for code in ["out:(1*3).{}", "out:7.{->$;1*3}"] {
        let (checker, _, _, snapshots) = capture_without_binary(code, "*");
        let point = checker.dispatch_ops.first_key_value().unwrap().0;
        assert!(snapshots.expressions[point].value.is_none(), "{code}");
    }
    let (checker, _, _, snapshots) = capture("f:(n<never>){out:7.{->$}}");
    let point = checker.dispatch_ops.first_key_value().unwrap().0;
    let bottom = snapshots.expressions[point].value.as_ref().unwrap();
    assert_eq!(bottom.domain, Domain::BOTTOM);
    assert_eq!(bottom.origin, None);
}

#[test]
pub(crate) fn scalar_results_require_a_supported_receiver_type() {
    for code in [
        "n<float64>:1.5;out:n.{->true}",
        "n:\"cat\";out:n.{->7}",
        "f:(n<float32><null>){out:n.{->true}}",
        "f:(n<boolean><int8>){out:n.{->true}}",
        "f:(n<uint8><boolean><null>){out:n.{->true}}",
        "n:7;out:(&n).{->true}",
    ] {
        let (checker, _, _, snapshots) = capture(code);
        let point = checker.dispatch_ops.first_key_value().unwrap().0;
        assert!(!snapshots.expressions.contains_key(point), "{code}");
    }
}
