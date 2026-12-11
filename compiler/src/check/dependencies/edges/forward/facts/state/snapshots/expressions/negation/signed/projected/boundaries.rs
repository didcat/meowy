use super::super::super::super::primaries::boundaries::setup as primary_setup;
use super::*;

pub(super) fn setup(
    check: impl FnOnce(
        &mut Checker,
        &mut Snapshots,
        PointId,
        Port,
        &mut observations::Observations<'_, '_>,
    ),
) {
    primary_setup(
        "n<int8>:=-128;-({->n;->tag:true;n=7})",
        |checker, snapshots, port, primary, obs| {
            let Port::Projection { point, step: 0 } = port else {
                panic!()
            };
            snapshots
                .primary_expression(port, &primary, obs, &mut checker.flow, Span::default())
                .unwrap();
            snapshots.parts += snapshots.expressions.remove(&point).unwrap().weight();
            let operation = &snapshots.rows[&Port::Operation(point)];
            let (incoming, control) = (operation.after, operation.control);
            let result = snapshots.rows.get_mut(&Port::Normal(point)).unwrap();
            result.before = incoming;
            result.after = incoming;
            result.control = control;
            check(checker, snapshots, point, port, obs);
        },
    );
}

#[test]
pub(crate) fn projected_signed_negation_keeps_unavailable_and_dependent_overflow_live() {
    for cause in 0..4 {
        setup(|checker, snapshots, point, port, obs| {
            let input = obs.negations[&point];
            let mut source = (*input.source).clone();
            let normal = Port::Normal(point);
            match cause {
                0 => {
                    snapshots.projections.remove(&port).unwrap();
                }
                1 => {
                    obs.scopes.remove(&obs.primaries[&port].block).unwrap();
                }
                2 => {
                    snapshots
                        .projections
                        .get_mut(&port)
                        .unwrap()
                        .value
                        .as_mut()
                        .unwrap()
                        .control = true
                }
                3 => {
                    let Effect::Unary(op) = &mut source.1 else {
                        panic!()
                    };
                    op.operation = false;
                    snapshots.rows.remove(&Port::Operation(point)).unwrap();
                    let row = snapshots.rows.get_mut(&normal).unwrap();
                    row.before = Value::Missing;
                    row.after = Value::Missing;
                    row.control = None;
                }
                _ => unreachable!(),
            }
            let input = observations::Negation {
                source: &source,
                ..input
            };
            let state = snapshots.rows[&normal].after;
            let len = snapshots.states.len();
            let saved = format!("{:?}", snapshots.projections);
            let control = snapshots
                .negation_expression(point, &input, obs, &mut checker.flow, Span::default())
                .unwrap();
            assert_eq!(control, (cause == 2).then_some(true), "{cause}");
            assert!(snapshots.expressions[&point].value.is_none(), "{cause}");
            assert_eq!(snapshots.rows[&normal].after, state, "{cause}");
            assert_eq!(snapshots.states.len(), len);
            assert_eq!(format!("{:?}", snapshots.projections), saved);
        });
    }
}

#[test]
pub(crate) fn projected_signed_negation_rejects_mismatched_primary_width_atomically() {
    setup(|checker, snapshots, point, port, obs| {
        let scope = obs.scopes.get_mut(&obs.primaries[&port].block).unwrap();
        scope.scalar.kind = ScalarKind::Int {
            bits: 16,
            signed: true,
        };
        let input = obs.negations[&point];
        let saved = format!("{snapshots:?}");
        let error = snapshots
            .negation_expression(point, &input, obs, &mut checker.flow, Span::default())
            .unwrap_err();
        assert!(error.message.contains("identity"));
        assert_eq!(format!("{snapshots:?}"), saved);
    });
}

#[test]
pub(crate) fn projected_signed_negation_reserves_exact_bottom_work_and_storage() {
    let span = Span::default();
    let mut measured = None;
    setup(|checker, snapshots, point, _, obs| {
        let input = obs.negations[&point];
        let start = checker.flow.work;
        let room = snapshots.room();
        snapshots
            .negation_expression(point, &input, obs, &mut checker.flow, span)
            .unwrap();
        let used = room - snapshots.room();
        assert_eq!(used, snapshots.expressions[&point].weight() + 1);
        measured = Some((checker.flow.work - start, used));
    });
    let (work, used) = measured.unwrap();

    for (room, short, pass) in [(used - 1, 0, false), (used, 1, false), (used, 0, true)] {
        setup(|checker, snapshots, point, port, obs| {
            let input = obs.negations[&point];
            let projection = snapshots.rows[&port].after;
            let len = snapshots.states.len();
            snapshots.parts = room;
            checker.flow.full = false;
            checker.flow.work = crate::flow::MAX_PROOF_WORK - work + short;
            let saved = format!("{snapshots:?}");

            let result = snapshots.negation_expression(point, &input, obs, &mut checker.flow, span);
            if pass {
                assert_eq!(result.unwrap(), None);
                assert_eq!(
                    snapshots.expressions[&point].value.as_ref().unwrap().domain,
                    Domain::BOTTOM
                );
                assert!(
                    matches!(snapshots.after(Port::Normal(point)), Some(View::Known(state)) if state.reach == FALSE)
                );
                assert_eq!(snapshots.rows[&Port::Operation(point)].after, projection);
                assert_eq!(snapshots.states.len(), len + 1);
                assert_eq!(snapshots.room(), 0);
            } else {
                assert!(result.unwrap_err().message.contains("budget"));
                assert_eq!(format!("{snapshots:?}"), saved);
            }
        });
    }
}
