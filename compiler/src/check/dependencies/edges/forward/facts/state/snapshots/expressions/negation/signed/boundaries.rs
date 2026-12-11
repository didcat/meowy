use super::super::super::super::capture::tests::capture_with;
use super::*;

pub(super) const OVERFLOW: &str = "n<int8>:=-128;-n;after:n";

pub(super) fn setup() -> (Checker, Reports, Snapshots, PointId) {
    let (checker, _, reports, snapshots) = capture_with(OVERFLOW, |obs| obs.negations.clear());
    let point = *checker.unaries.last_key_value().unwrap().0;
    (checker, reports, snapshots, point)
}

#[test]
pub(crate) fn signed_negation_snapshots_keep_unavailable_and_dependent_overflow_live() {
    for (cause, control) in [(0, None), (1, None), (2, Some(true))] {
        let (checker, _, _, snapshots) = capture_with("n<int8>:=-128;-(n);after:n", |obs| {
            let (_, input) = obs
                .negations
                .iter_mut()
                .max_by_key(|(point, _)| **point)
                .unwrap();
            let Effect::Unary(op) = &input.source.1 else {
                panic!()
            };
            match cause {
                0 => {
                    obs.forwarded.remove(&Port::Normal(op.input)).unwrap();
                }
                1 => input.control = None,
                2 => input.control = Some(true),
                _ => unreachable!(),
            }
        });
        let point = *checker.unaries.last_key_value().unwrap().0;
        assert!(snapshots.expressions[&point].value.is_none());
        assert_eq!(snapshots.rows[&Port::Normal(point)].control, control);
        assert!(
            matches!(snapshots.after(Port::Normal(point)), Some(View::Known(state)) if state.reach != FALSE)
        );
    }

    let (checker, _, _, snapshots) = capture_with("n<int8>:=5;-n", |obs| {
        obs.negations.values_mut().next().unwrap().control = Some(true);
    });
    let point = *checker.unaries.last_key_value().unwrap().0;
    let value = snapshots.expressions[&point].value.as_ref().unwrap();
    assert!(value.control);
    assert_eq!(
        value.domain,
        Domain::integer(-5, &mut Flow::default(), Span::default()).unwrap()
    );
}

#[test]
pub(crate) fn signed_negation_snapshots_require_a_matching_live_operation() {
    let (mut checker, mut reports, mut snapshots, point) = setup();
    let (_, Effect::Unary(op)) = reports.effects.get_mut(&point).unwrap() else {
        panic!()
    };
    op.operation = false;
    snapshots.rows.remove(&Port::Operation(point)).unwrap();
    let row = snapshots.rows.get_mut(&Port::Normal(point)).unwrap();
    row.before = Value::Missing;
    row.after = Value::Missing;
    row.control = None;
    let definitions = definitions::Definitions::default();
    let observations = observations::Observations::new(&definitions);
    let input = observations::Negation {
        point,
        source: &reports.effects[&point],
        control: Some(false),
    };
    let len = snapshots.states.len();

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
    assert_eq!(snapshots.after(Port::Normal(point)), Some(View::Missing));
    assert_eq!(snapshots.states.len(), len);
}

#[test]
pub(crate) fn signed_negation_snapshots_reject_out_of_width_operand_facts() {
    let (mut checker, reports, mut snapshots, point) = setup();
    let input = observations::Negation {
        point,
        source: &reports.effects[&point],
        control: Some(false),
    };
    let Effect::Unary(op) = &input.source.1 else {
        panic!()
    };
    let span = Span::default();
    let value = snapshots
        .expressions
        .get_mut(&op.input)
        .unwrap()
        .value
        .as_mut()
        .unwrap();
    value.domain = Domain::integer(128, &mut checker.flow, span).unwrap();
    let definitions = definitions::Definitions::default();
    let observations = observations::Observations::new(&definitions);
    let saved = format!("{snapshots:?}");

    let error = snapshots
        .negation_expression(point, &input, &observations, &mut checker.flow, span)
        .unwrap_err();
    assert!(error.message.contains("identity"));
    assert_eq!(format!("{snapshots:?}"), saved);
}

#[test]
pub(crate) fn signed_negation_snapshots_reserve_exact_bottom_work_and_storage() {
    let (mut checker, reports, mut snapshots, point) = setup();
    let input = observations::Negation {
        point,
        source: &reports.effects[&point],
        control: Some(false),
    };
    let span = Span::default();
    let definitions = definitions::Definitions::default();
    let observations = observations::Observations::new(&definitions);
    let room = snapshots.room();
    let start = checker.flow.work;
    snapshots
        .negation_expression(point, &input, &observations, &mut checker.flow, span)
        .unwrap();
    let cost = checker.flow.work - start;
    let used = room - snapshots.room();
    let expected = snapshots.expressions.remove(&point).unwrap();
    assert_eq!(used, expected.weight() + 1);

    for (room, short, pass) in [(used - 1, 0, false), (used, 1, false), (used, 0, true)] {
        let (mut checker, reports, mut snapshots, point) = setup();
        let input = observations::Negation {
            point,
            source: &reports.effects[&point],
            control: Some(false),
        };
        snapshots.parts = room;
        checker.flow.full = false;
        checker.flow.work = crate::flow::MAX_PROOF_WORK - cost + short;
        let saved = format!("{snapshots:?}");
        let len = snapshots.states.len();

        let result =
            snapshots.negation_expression(point, &input, &observations, &mut checker.flow, span);
        if pass {
            assert_eq!(result.unwrap(), None);
            assert_eq!(snapshots.expressions[&point], expected);
            assert_eq!(snapshots.room(), 0);
            assert_eq!(snapshots.states.len(), len + 1);
            assert!(
                matches!(snapshots.after(Port::Normal(point)), Some(View::Known(state)) if state.reach == FALSE)
            );
        } else {
            assert!(result.unwrap_err().message.contains("budget"));
            assert_eq!(format!("{snapshots:?}"), saved);
        }
    }
}
