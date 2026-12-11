use super::super::super::primaries::boundaries::setup as primary_setup;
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
        "x:=true;!({->x;->tag:7;x=false})",
        |checker, snapshots, port, primary, obs| {
            let Port::Projection { point, step: 0 } = port else {
                panic!()
            };
            snapshots
                .primary_expression(port, &primary, obs, &mut checker.flow, Span::default())
                .unwrap();
            snapshots.parts += snapshots.expressions.remove(&point).unwrap().weight();
            check(checker, snapshots, point, port, obs);
        },
    );
}

#[test]
pub(crate) fn projected_boolean_negation_rejects_changed_primary_evidence_atomically() {
    for fault in 0..9 {
        setup(|checker, snapshots, point, port, obs| {
            let primary = obs.primaries.get_mut(&port).unwrap();
            let fact = snapshots.projections.get_mut(&port).unwrap();
            match fault {
                0 => primary.owner += 1,
                1 => primary.input = point,
                2 => primary.control = !primary.control,
                3 => obs.scopes.get_mut(&primary.block).unwrap().scalar.nullable = true,
                4 => snapshots.rows.get_mut(&port).unwrap().before = Value::Missing,
                5 => {
                    snapshots
                        .rows
                        .get_mut(&Port::Operation(point))
                        .unwrap()
                        .control = None
                }
                6 => fact.owner += 1,
                7 => fact.value.as_mut().unwrap().local = Some(0),
                8 => fact.value.as_mut().unwrap().domain = Domain::NULL,
                _ => unreachable!(),
            }
            let saved = format!("{snapshots:?}");
            let input = obs.negations[&point];
            let result = snapshots.negation_expression(
                point,
                &input,
                obs,
                &mut checker.flow,
                Span::default(),
            );
            assert!(result.unwrap_err().message.contains("identity"), "{fault}");
            assert_eq!(format!("{snapshots:?}"), saved);
        });
    }
}

#[test]
pub(crate) fn projected_boolean_negation_keeps_missing_stage_and_scope_evidence_unavailable() {
    for missing in 0..4 {
        setup(|checker, snapshots, point, port, obs| {
            let input = obs.negations[&point];
            let mut source = (*input.source).clone();
            let primary = obs.primaries[&port];
            let operation = Port::Operation(point);
            let result = Port::Normal(point);
            match missing {
                0 => {
                    obs.scopes.remove(&primary.block);
                }
                1 => {
                    snapshots.projections.remove(&port);
                }
                2 => {
                    let Effect::Unary(op) = &mut source.1 else {
                        panic!()
                    };
                    op.operation = false;
                    snapshots.rows.remove(&operation);
                    let row = snapshots.rows.get_mut(&result).unwrap();
                    row.before = Value::Missing;
                    row.after = Value::Missing;
                    row.control = None;
                }
                3 => {
                    for stage in [Port::Normal(primary.input), port, operation, result] {
                        snapshots.rows.get_mut(&stage).unwrap().control = None;
                    }
                }
                _ => unreachable!(),
            }
            let input = observations::Negation {
                source: &source,
                ..input
            };
            let control = snapshots
                .negation_expression(point, &input, obs, &mut checker.flow, Span::default())
                .unwrap();
            assert_eq!(control, None, "{missing}");
            assert!(snapshots.expressions[&point].value.is_none(), "{missing}");
        });
    }
}

#[test]
pub(crate) fn projected_boolean_negation_preserves_known_projection_control() {
    setup(|checker, snapshots, point, port, obs| {
        let fact = snapshots.projections.get_mut(&port).unwrap();
        fact.value.as_mut().unwrap().control = true;
        let saved = format!("{fact:?}");
        let input = obs.negations[&point];
        let control = snapshots
            .negation_expression(point, &input, obs, &mut checker.flow, Span::default())
            .unwrap();
        assert_eq!(control, Some(true));
        let value = snapshots.expressions[&point].value.as_ref().unwrap();
        assert!(value.control);
        assert_eq!(value.domain, Domain::boolean(false));
        assert_eq!(format!("{:?}", snapshots.projections[&port]), saved);
    });
}

#[test]
pub(crate) fn projected_boolean_negation_reserves_exact_result_work_and_storage() {
    setup(|checker, snapshots, point, _, obs| {
        let span = Span::default();
        let input = obs.negations[&point];
        let start = checker.flow.work;
        snapshots
            .negation_expression(point, &input, obs, &mut checker.flow, span)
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
            let result = snapshots.negation_expression(point, &input, obs, &mut checker.flow, span);
            if pass {
                assert_eq!(result.unwrap(), Some(false));
                assert_eq!(snapshots.expressions[&point], expected);
                assert_eq!(snapshots.room(), 0);
            } else {
                assert!(result.unwrap_err().message.contains("budget"));
                assert_eq!(format!("{snapshots:?}"), saved);
            }
        }
    });
}
