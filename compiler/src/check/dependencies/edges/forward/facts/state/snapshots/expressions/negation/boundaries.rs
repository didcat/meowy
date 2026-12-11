use super::super::super::capture::tests::{capture, capture_with};
use super::*;

pub(self) const COMPLEMENT: &str = "bits:@\"bits\";f:(n<uint8>){bits.not((n))}";

pub(self) fn setup(code: &str) -> (Checker, Reports, Snapshots, PointId) {
    let (checker, _, reports, mut snapshots) = capture(code);
    let point = *checker.unaries.first_key_value().unwrap().0;
    snapshots.expressions.remove(&point).unwrap();
    (checker, reports, snapshots, point)
}

#[test]
pub(crate) fn boolean_negation_snapshots_keep_unknown_and_dependent_control() {
    for (fault, control) in [(0, None), (1, None), (2, Some(true)), (3, Some(true))] {
        let (checker, _, _, snapshots) = capture_with("f:(b<boolean>){|!(b)|b}", |obs| {
            let input = obs.negations.values_mut().next().unwrap();
            let Effect::Unary(op) = &input.source.1 else {
                panic!()
            };
            let operand = Port::Normal(op.input);
            match fault {
                0 => {
                    obs.forwarded.remove(&operand).unwrap();
                }
                1 => input.control = None,
                2 => input.control = Some(true),
                3 => obs.forwarded.get_mut(&operand).unwrap().control = true,
                _ => unreachable!(),
            }
        });
        let point = *checker.unaries.first_key_value().unwrap().0;
        let value = snapshots.expressions[&point].value.as_ref();
        assert_eq!(snapshots.rows[&Port::Normal(point)].control, control);
        assert_eq!(value.map(|value| value.control), control);
        if let Some(value) = value {
            assert_eq!(value.domain.values, Some(Values::Bool(3)));
        }
        let guard = snapshots.guards.values().next().unwrap();
        let expected = if control.is_some() {
            guards::Authority::Dependent
        } else {
            guards::Authority::Unknown
        };
        assert_eq!(guard.authority, expected);
    }
}

#[test]
pub(crate) fn boolean_negation_snapshots_require_operation_and_keep_stopped_inputs_unobserved() {
    let (mut checker, mut reports, mut snapshots, point) = setup("!false");
    let (_, Effect::Unary(op)) = reports.effects.get_mut(&point).unwrap() else {
        panic!()
    };
    op.operation = false;
    snapshots.rows.remove(&Port::Operation(point)).unwrap();
    let row = snapshots.rows.get_mut(&Port::Normal(point)).unwrap();
    row.before = Value::Missing;
    row.after = Value::Missing;
    row.control = None;
    let input = observations::Negation {
        point,
        source: &reports.effects[&point],
        control: Some(false),
    };
    let definitions = definitions::Definitions::default();
    let observations = observations::Observations::new(&definitions);
    let control = snapshots
        .negation_expression(
            point,
            &input,
            &observations,
            &mut checker.flow,
            Span::default(),
        )
        .unwrap();
    assert_eq!(control, None);
    assert!(snapshots.expressions[&point].value.is_none());

    let (checker, _, _, snapshots) =
        capture("d:@\"debug\";stop<never>:(){d.panic(\"stop\")};!stop()");
    let point = *checker.unaries.first_key_value().unwrap().0;
    assert!(!snapshots.expressions.contains_key(&point));
    assert_eq!(snapshots.after(Port::Operation(point)), None);
    assert_eq!(snapshots.after(Port::Normal(point)), None);
}

#[test]
pub(crate) fn boolean_negation_snapshots_reject_stale_and_nonboolean_histories_atomically() {
    let definitions = definitions::Definitions::default();
    let observations = observations::Observations::new(&definitions);
    for fault in 0..6 {
        let (mut checker, reports, mut snapshots, point) = setup("!false");
        let unary = &checker.unaries[&point];
        let mut input = observations::Negation {
            point,
            source: &reports.effects[&point],
            control: Some(false),
        };
        let operand = snapshots.expressions.get_mut(&unary.input).unwrap();
        match fault {
            0 => input.point += 1,
            1 => operand.owner += 1,
            2 => operand.value.as_mut().unwrap().domain.null = true,
            3 => operand.value.as_mut().unwrap().domain.values = Some(Values::Bool(4)),
            4 => {
                snapshots
                    .rows
                    .get_mut(&Port::Operation(point))
                    .unwrap()
                    .after = Value::Missing
            }
            5 => {
                snapshots
                    .rows
                    .get_mut(&Port::Entry(unary.input))
                    .unwrap()
                    .after = Value::Missing
            }
            _ => unreachable!(),
        }
        let saved = format!("{snapshots:?}");
        let error = snapshots
            .negation_expression(
                point,
                &input,
                &observations,
                &mut checker.flow,
                Span::default(),
            )
            .unwrap_err();
        assert!(error.message.contains("identity"), "{fault}");
        assert_eq!(format!("{snapshots:?}"), saved);
    }
}

#[test]
pub(crate) fn boolean_negation_snapshots_publish_only_at_exact_work_and_storage_limits() {
    check_direct_limits("!false");
}

#[test]
pub(crate) fn integer_complement_snapshots_publish_only_at_exact_work_and_storage_limits() {
    check_direct_limits(COMPLEMENT);
}

pub(self) fn check_direct_limits(code: &str) {
    let (mut checker, reports, mut snapshots, point) = setup(code);
    let input = observations::Negation {
        point,
        source: &reports.effects[&point],
        control: Some(false),
    };
    let span = Span::default();
    let definitions = definitions::Definitions::default();
    let observations = observations::Observations::new(&definitions);
    let start = checker.flow.work;
    snapshots
        .negation_expression(point, &input, &observations, &mut checker.flow, span)
        .unwrap();
    let cost = checker.flow.work - start;
    let expected = snapshots.expressions.remove(&point).unwrap();
    let weight = expected.weight();

    for (room, short, pass) in [
        (weight - 1, 0, false),
        (weight, 1, false),
        (weight, 0, true),
    ] {
        snapshots.parts = room;
        checker.flow.full = false;
        checker.flow.work = crate::flow::MAX_PROOF_WORK - cost + short;
        let saved = format!("{snapshots:?}");
        let result =
            snapshots.negation_expression(point, &input, &observations, &mut checker.flow, span);
        if pass {
            assert_eq!(result.unwrap(), Some(false));
            assert_eq!(snapshots.expressions[&point], expected);
            assert_eq!(snapshots.room(), 0);
        } else {
            assert!(result.unwrap_err().message.contains("budget"));
            assert_eq!(format!("{snapshots:?}"), saved);
        }
    }
}

#[test]
pub(crate) fn integer_complement_snapshots_preserve_missing_and_dependent_histories() {
    for (fault, control) in [(0, None), (1, None), (2, Some(true)), (3, Some(true))] {
        let (mut checker, _, _, snapshots) = capture_with(COMPLEMENT, |obs| {
            let input = obs.negations.values_mut().next().unwrap();
            let Effect::Unary(op) = &input.source.1 else {
                panic!()
            };
            let operand = Port::Normal(op.input);
            match fault {
                0 => {
                    obs.forwarded.remove(&operand).unwrap();
                }
                1 => input.control = None,
                2 => input.control = Some(true),
                3 => obs.forwarded.get_mut(&operand).unwrap().control = true,
                _ => unreachable!(),
            }
        });
        let point = *checker.unaries.first_key_value().unwrap().0;
        let result = Port::Normal(point);
        let value = snapshots.expressions[&point].value.as_ref();
        assert_eq!(snapshots.rows[&result].control, control);
        assert_eq!(value.map(|value| value.control), control);
        assert!(
            matches!(snapshots.after(result), Some(View::Known(state)) if state.reach != FALSE)
        );
        if let Some(value) = value {
            let full = Domain::scalar(
                ScalarKind::Int {
                    bits: 8,
                    signed: false,
                },
                &mut checker.flow,
                Span::default(),
            )
            .unwrap()
            .unwrap();
            assert_eq!(value.domain, full);
        }
    }
}

#[test]
pub(crate) fn integer_complement_snapshots_reject_out_of_width_facts_atomically() {
    let (mut checker, reports, mut snapshots, point) = setup(COMPLEMENT);
    let span = Span::default();
    let operand = checker.unaries[&point].input;
    let value = snapshots
        .expressions
        .get_mut(&operand)
        .unwrap()
        .value
        .as_mut()
        .unwrap();
    value.domain = Domain::integer(256, &mut checker.flow, span).unwrap();
    let input = observations::Negation {
        point,
        source: &reports.effects[&point],
        control: Some(false),
    };
    let definitions = definitions::Definitions::default();
    let observations = observations::Observations::new(&definitions);
    let saved = format!("{snapshots:?}");

    let error = snapshots
        .negation_expression(point, &input, &observations, &mut checker.flow, span)
        .unwrap_err();
    assert!(error.message.contains("identity"));
    assert_eq!(format!("{snapshots:?}"), saved);
}
