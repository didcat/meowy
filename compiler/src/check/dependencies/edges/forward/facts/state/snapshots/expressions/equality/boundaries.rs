use super::super::super::{
    capture::tests::{capture, capture_with, capture_without_binary},
    guards::Authority,
};
use super::*;

#[test]
pub(crate) fn boolean_comparison_guards_require_available_independent_history() {
    for (control, expected) in [
        (Some(false), Authority::Boolean(2)),
        (Some(true), Authority::Dependent),
        (None, Authority::Unknown),
    ] {
        let (checker, _, _, snapshots) =
            capture_with("get<boolean><null>:(){->false};a:get();|a==a|1", |obs| {
                assert_eq!(obs.binary_results.len(), 1);
                obs.binary_results.values_mut().next().unwrap().control = control;
            });
        let point = checker.binaries.first_key_value().unwrap().0;
        let value = snapshots.expressions[point].value.as_ref();
        assert_eq!(value.map(|value| value.control), control);
        assert_eq!(
            snapshots.guards.values().next().unwrap().authority,
            expected
        );
    }
    let (checker, _, _, snapshots) =
        capture_without_binary("get<boolean>:(n<int32>){->true};|get(1*3)==true|1", "*");
    let point = checker
        .binaries
        .iter()
        .find(|(_, op)| op.op == "==")
        .unwrap()
        .0;
    assert!(snapshots.expressions[point].value.is_none());
    assert_eq!(
        snapshots.guards.values().next().unwrap().authority,
        Authority::Unknown
    );
}

#[test]
pub(crate) fn boolean_comparison_boundaries_keep_bottom_stops_and_unsupported_types_distinct() {
    let (checker, _, _, snapshots) = capture("f:(n<never>,a<boolean><null>){a!=a}");
    let point = checker.binaries.first_key_value().unwrap().0;
    let value = snapshots.expressions[point].value.as_ref().unwrap();
    assert_eq!(value.domain, Domain::BOTTOM);
    assert_eq!(value.origin, None);
    for code in [
        "stop<never>:(){@\"debug\".panic(\"stop\")};a<boolean><null>:null;a==stop()",
        "stop<never>:(){@\"debug\".panic(\"stop\")};a<boolean><null>:null;stop()!=a",
        "a<float32><null>:null;a==a",
        "a<boolean><int8>:true;a!=a",
        "r:{->false;->tag:1};r==true",
    ] {
        let (checker, _, _, snapshots) = capture(code);
        let (&point, op) = checker.binaries.first_key_value().unwrap();
        assert!(!snapshots.expressions.contains_key(&point), "{code}");
        assert_eq!(
            snapshots.rows.contains_key(&Port::Normal(point)),
            op.plan.normal == [true; 2]
        );
    }
}

#[test]
pub(crate) fn boolean_comparison_guards_preserve_dependence_from_either_operand() {
    let code = "a<boolean>:(){->true};b<boolean>:(){->false};|a()!=b()|1";
    for function in [0, 1] {
        let (checker, _, _, snapshots) = capture_with(code, |obs| {
            for (port, control) in &mut obs.call_controls {
                let (
                    _,
                    Effect::Call {
                        function: callee, ..
                    },
                ) = obs.sources[port]
                else {
                    panic!()
                };
                *control = Some(*callee == function);
            }
        });
        let point = checker.binaries.first_key_value().unwrap().0;
        let value = snapshots.expressions[point].value.as_ref().unwrap();
        assert!(value.control);
        assert_eq!(value.domain.values, Some(Values::Bool(3)));
        assert_eq!(
            snapshots.guards.values().next().unwrap().authority,
            Authority::Dependent
        );
    }
}

#[test]
pub(crate) fn boolean_comparison_boundaries_keep_incomplete_operand_histories_unknown() {
    for missing in 0..5 {
        let (mut checker, _, mut reports, mut snapshots) = capture("a<boolean><null>:null;a==a");
        let (&point, op) = checker.binaries.first_key_value().unwrap();
        let [left, right] = op.inputs;
        snapshots.expressions.remove(&point).unwrap();
        match missing {
            0 | 1 => {
                snapshots
                    .rows
                    .remove(&Port::Entry([left, right][missing]))
                    .unwrap();
            }
            2 | 3 => {
                snapshots
                    .expressions
                    .remove(&[left, right][missing - 2])
                    .unwrap();
            }
            _ => {
                snapshots.rows.remove(&Port::Operation(point)).unwrap();
                let row = snapshots.rows.get_mut(&Port::Normal(point)).unwrap();
                row.before = Value::Missing;
                row.after = Value::Missing;
                row.control = None;
                let (_, Effect::Binary(op)) = reports.effects.get_mut(&point).unwrap() else {
                    panic!()
                };
                op.operation = false;
            }
        }
        let input = observations::BinaryResult {
            point,
            source: &reports.effects[&point],
            control: Some(false),
        };
        let definitions = definitions::Definitions::default();
        let obs = observations::Observations::new(&definitions);
        assert_eq!(
            snapshots
                .binary_expression(point, &input, &obs, &mut checker.flow, Span::default())
                .unwrap(),
            None,
            "{missing}"
        );
        assert!(snapshots.expressions[&point].value.is_none());
    }
}

#[test]
pub(crate) fn boolean_comparison_boundaries_reserve_exact_work_and_storage_before_publication() {
    let (mut checker, _, reports, mut snapshots) = capture("a<boolean><null>:null;a==a;a!=a");
    let (&point, _) = checker.binaries.first_key_value().unwrap();
    let (&other, _) = checker.binaries.last_key_value().unwrap();
    let input = observations::BinaryResult {
        point,
        source: &reports.effects[&point],
        control: Some(false),
    };
    let wrong = observations::BinaryResult {
        point: other,
        source: &reports.effects[&other],
        control: Some(false),
    };
    let span = Span::default();
    let expected = snapshots.expressions.remove(&point).unwrap();
    let before = format!("{snapshots:?}");
    let definitions = definitions::Definitions::default();
    let mut observations = observations::Observations::new(&definitions);
    observations.binary_results.insert(point, input);
    observations
        .sources
        .insert(Port::Operation(point), wrong.source);
    assert!(
        snapshots
            .expression(Port::Normal(point), &observations, &mut checker.flow, span)
            .unwrap_err()
            .message
            .contains("identity")
    );
    assert!(
        snapshots
            .binary_expression(point, &wrong, &observations, &mut checker.flow, span)
            .unwrap_err()
            .message
            .contains("identity")
    );
    assert_eq!(format!("{snapshots:?}"), before);
    observations
        .sources
        .insert(Port::Operation(point), input.source);
    let start = checker.flow.work;
    snapshots
        .binary_expression(point, &input, &observations, &mut checker.flow, span)
        .unwrap();
    let cost = checker.flow.work - start;
    assert_eq!(snapshots.expressions.remove(&point).unwrap(), expected);
    let weight = expected.weight();
    for (parts, short, pass) in [
        (weight - 1, 0, false),
        (weight, 1, false),
        (weight, 0, true),
    ] {
        snapshots.parts = parts;
        checker.flow.work = crate::flow::MAX_PROOF_WORK - cost + short;
        checker.flow.full = false;
        let before = format!("{snapshots:?}");
        let result =
            snapshots.binary_expression(point, &input, &observations, &mut checker.flow, span);
        if pass {
            assert_eq!(result.unwrap(), Some(false));
            assert_eq!(snapshots.expressions[&point], expected);
            assert_eq!(snapshots.parts, 0);
        } else {
            assert!(result.unwrap_err().message.contains("budget"));
            assert_eq!(format!("{snapshots:?}"), before);
        }
    }
}
