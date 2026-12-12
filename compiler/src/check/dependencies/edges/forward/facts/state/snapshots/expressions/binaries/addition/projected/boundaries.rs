use super::super::super::super::super::capture::tests::capture_with;
use super::super::super::super::primaries::boundaries::setup_from;
use super::*;

fn with_unpublished_overflow<T>(
    check: impl FnOnce(&mut Checker, &mut Snapshots, PointId, &observations::Observations<'_, '_>) -> T,
) -> T {
    let captured = capture_with(OVERFLOW, |obs| obs.binary_results.clear());
    setup_from(captured, |checker, snapshots, port, primary, obs| {
        let Port::Projection { point, .. } = port else {
            panic!()
        };
        snapshots
            .primary_expression(port, &primary, obs, &mut checker.flow, Span::default())
            .unwrap();
        assert!(!snapshots.expressions.contains_key(&point));
        check(checker, snapshots, point, obs)
    })
}

#[test]
pub(crate) fn projected_addition_keeps_overflow_with_missing_or_dependent_primaries_live() {
    for step in [0, 1] {
        for control in [None, Some(true)] {
            with_unpublished_overflow(|checker, snapshots, point, obs| {
                let port = Port::Projection { point, step };
                let primary = snapshots.projections.get_mut(&port).unwrap();
                if let Some(control) = control {
                    primary.value.as_mut().unwrap().control = control;
                } else {
                    primary.value = None;
                }
                let saved = format!("{:?}", snapshots.projections);
                let normal = Port::Normal(point);
                let incoming = snapshots.rows[&normal].after;
                let actual = snapshots
                    .binary_expression(
                        point,
                        &obs.binary_results[&point],
                        obs,
                        &mut checker.flow,
                        Span::default(),
                    )
                    .unwrap();

                assert_eq!(actual, control);
                assert!(snapshots.expressions[&point].value.is_none());
                assert_eq!(snapshots.rows[&normal].after, incoming);
                assert!(
                    matches!(snapshots.after(normal), Some(View::Known(state)) if state.reach != FALSE)
                );
                assert_eq!(format!("{:?}", snapshots.projections), saved);
            });
        }
    }
}

#[test]
pub(crate) fn projected_addition_reserves_the_result_and_bottom_together() {
    let span = Span::default();
    let (cost, used) = with_unpublished_overflow(|checker, snapshots, point, obs| {
        let start = checker.flow.work;
        let room = snapshots.room();
        snapshots
            .binary_expression(
                point,
                &obs.binary_results[&point],
                obs,
                &mut checker.flow,
                span,
            )
            .unwrap();
        let used = room - snapshots.room();
        assert_eq!(used, snapshots.expressions[&point].weight() + 1);
        (checker.flow.work - start, used)
    });

    for (room, short, pass) in [(used - 1, 0, false), (used, 1, false), (used, 0, true)] {
        with_unpublished_overflow(|checker, snapshots, point, obs| {
            snapshots.parts = room;
            checker.flow.work = crate::flow::MAX_PROOF_WORK - cost + short;
            checker.flow.full = false;
            let before = format!("{snapshots:?}");
            let saved = format!("{:?}", snapshots.projections);
            let operation = snapshots.rows[&Port::Operation(point)].after;
            let count = snapshots.states.len();
            let result = snapshots.binary_expression(
                point,
                &obs.binary_results[&point],
                obs,
                &mut checker.flow,
                span,
            );
            if pass {
                assert_eq!(result.unwrap(), None);
                assert_eq!(
                    snapshots.expressions[&point].value.as_ref().unwrap().domain,
                    Domain::BOTTOM
                );
                assert!(
                    matches!(snapshots.after(Port::Normal(point)), Some(View::Known(state)) if state.reach == FALSE)
                );
                assert_eq!(snapshots.rows[&Port::Operation(point)].after, operation);
                assert_eq!(format!("{:?}", snapshots.projections), saved);
                assert_eq!(snapshots.states.len(), count + 1);
                assert_eq!(snapshots.room(), 0);
            } else {
                assert!(result.unwrap_err().message.contains("budget"));
                assert_eq!(format!("{snapshots:?}"), before);
            }
        });
    }
}
