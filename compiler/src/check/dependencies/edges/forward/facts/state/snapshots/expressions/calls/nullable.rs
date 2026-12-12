use super::super::super::capture::tests::{capture, capture_with, capture_without_binary};
use super::*;

#[test]
pub(crate) fn nullable_call_values_use_the_whole_signature_and_a_fresh_origin_per_call() {
    for ty in [
        "boolean", "int8", "uint8", "int16", "uint16", "int32", "uint32", "int64", "uint64",
    ] {
        let literal = if ty == "boolean" { "false" } else { "1" };
        let source = format!(
            "f<{ty}><null>:(x<{ty}><null>){{->x}};alias:f;alias(null);v<{ty}>:{literal};v.(alias)"
        );
        let (mut checker, program, _, snapshots) = capture(&source);
        let declared = Domain::declared(
            &program.functions[0].result,
            &mut checker.flow,
            Span::default(),
        )
        .unwrap()
        .unwrap();
        assert!(declared.null && declared.values.is_some());
        assert_eq!(checker.invocations.len(), 2);
        for call in checker.invocations.values() {
            let arg = snapshots.expressions[&call.args[0]].value.as_ref().unwrap();
            let value = snapshots.expressions[&call.point].value.as_ref().unwrap();
            assert_ne!(arg.domain, declared);
            assert_eq!(value.domain, declared, "{ty}");
            assert_eq!(
                value.origin,
                Some(Origin::Expression(call.owner, call.point))
            );
            assert_ne!(value.origin, arg.origin);
            assert_eq!(
                (value.local, value.version, value.control),
                (None, None, false)
            );
        }
    }
}

#[test]
pub(crate) fn nullable_call_values_keep_stopped_unknown_and_unreachable_inputs_distinct() {
    let (checker, _, _, snapshots) =
        capture("f<boolean><null>:(x<int32>){->true};f(@\"debug\".panic(\"stop\"))");
    let call = checker.invocations.first_key_value().unwrap().1;
    assert!(!snapshots.rows.contains_key(&Port::Operation(call.point)));
    assert!(!snapshots.expressions.contains_key(&call.point));

    let (checker, _, _, snapshots) =
        capture_without_binary("f<boolean><null>:(x<int32>){->true};f(1*3)", "*");
    let call = checker.invocations.first_key_value().unwrap().1;
    assert!(snapshots.expressions[&call.point].value.is_none());

    let (checker, _, _, snapshots) = capture("f<boolean><null>:(){->true};g:(n<never>){f()}");
    let call = checker.invocations.first_key_value().unwrap().1;
    let value = snapshots.expressions[&call.point].value.as_ref().unwrap();
    assert_eq!(value.domain, Domain::BOTTOM);
    assert_eq!(value.origin, None);
}

#[test]
pub(crate) fn nullable_call_values_follow_entry_control_and_keep_callee_bodies_opaque() {
    for control in [Some(false), Some(true), None] {
        let source = "f<int8><null>:(){@\"debug\".panic(\"stop\")};f()";
        let (mut checker, program, _, snapshots) = capture_with(source, |obs| {
            assert_eq!(obs.call_controls.len(), 1);
            *obs.call_controls.values_mut().next().unwrap() = control;
        });
        let call = checker.invocations.first_key_value().unwrap().1;
        let value = snapshots.expressions[&call.point].value.as_ref();
        assert_eq!(value.map(|value| value.control), control);
        if let Some(value) = value {
            assert_eq!(
                value.domain,
                Domain::declared(
                    &program.functions[0].result,
                    &mut checker.flow,
                    Span::default()
                )
                .unwrap()
                .unwrap()
            );
        }
    }
}

#[test]
pub(crate) fn nullable_call_values_propagate_argument_dependence_with_separate_origins() {
    let source = "f<int8><null>:(){->null};g<boolean><null>:(x<int8><null>){->false};g(f())";
    let (checker, _, _, snapshots) = capture_with(source, |obs| {
        for (port, control) in &mut obs.call_controls {
            let (_, Effect::Call { function, .. }) = obs.sources[port] else {
                panic!()
            };
            *control = Some(*function == 0);
        }
    });
    assert_eq!(checker.invocations.len(), 2);
    for call in checker.invocations.values() {
        let value = snapshots.expressions[&call.point].value.as_ref().unwrap();
        assert!(value.control && value.domain.null);
        assert_eq!(
            value.origin,
            Some(Origin::Expression(call.owner, call.point))
        );
    }
}

#[test]
pub(crate) fn nullable_call_values_exclude_mixed_unions_and_unsupported_members() {
    for ty in [
        "int8><boolean",
        "boolean><int8><null",
        "float32><null",
        "string><null",
    ] {
        let source = format!("f<{ty}>:(){{@\"debug\".panic(\"stop\")}};f()");
        let (checker, _, _, snapshots) = capture(&source);
        let call = checker.invocations.first_key_value().unwrap().1;
        assert!(
            snapshots.rows.contains_key(&Port::Normal(call.point)),
            "{ty}"
        );
        assert!(!snapshots.expressions.contains_key(&call.point), "{ty}");
    }
}
