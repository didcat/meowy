use super::super::super::primaries::boundaries::setup;
use super::*;

pub(super) fn inspect(
    source: &str,
    check: impl FnOnce(
        &mut Checker,
        &mut Snapshots,
        PointId,
        Forward,
        &mut observations::Observations<'_, '_>,
    ),
) {
    setup(source, |checker, snapshots, port, primary, obs| {
        snapshots
            .primary_expression(port, &primary, obs, &mut checker.flow, Span::default())
            .unwrap();
        let Port::Projection { point, .. } = port else {
            panic!()
        };
        let forward = obs.forwarded[&Port::Normal(point)];
        snapshots.parts += snapshots.expressions.remove(&point).unwrap().weight();
        check(checker, snapshots, point, forward, obs);
    });
}

#[test]
pub(crate) fn projected_forward_publication_rejects_stale_histories_atomically() {
    for fault in 0..12 {
        inspect(
            "r:{->7;->tag:false};v<int32>:r",
            |checker, snapshots, point, mut forward, obs| {
                let port = forward.input;
                let block = obs.primaries[&port].block;
                match fault {
                    0 => forward.owner += 1,
                    1 => forward.input = Port::Normal(point),
                    2 => snapshots.rows.get_mut(&Port::Normal(point)).unwrap().owner += 1,
                    3 => {
                        snapshots.rows.get_mut(&Port::Normal(point)).unwrap().before =
                            Value::Missing
                    }
                    4 => snapshots.rows.get_mut(&port).unwrap().owner += 1,
                    5 => snapshots.rows.get_mut(&port).unwrap().before = Value::Missing,
                    6 => snapshots.rows.get_mut(&port).unwrap().control = None,
                    7 => snapshots.projections.get_mut(&port).unwrap().owner += 1,
                    8 => obs.primaries.get_mut(&port).unwrap().owner += 1,
                    9 => obs.scopes.get_mut(&block).unwrap().owner += 1,
                    10 => {
                        obs.primaries.remove(&port);
                    }
                    11 => {
                        snapshots
                            .projections
                            .get_mut(&port)
                            .unwrap()
                            .value
                            .as_mut()
                            .unwrap()
                            .local = Some(0)
                    }
                    _ => unreachable!(),
                }
                let saved = format!("{snapshots:?}{obs:?}");
                assert!(
                    snapshots
                        .projected_expression(
                            point,
                            &forward,
                            obs,
                            &mut checker.flow,
                            Span::default()
                        )
                        .unwrap_err()
                        .message
                        .contains("identity"),
                    "{fault}"
                );
                assert_eq!(format!("{snapshots:?}{obs:?}"), saved);
            },
        );
    }
}

#[test]
pub(crate) fn projected_forward_values_keep_missing_control_and_incompatible_domains_unavailable() {
    for fault in 0..7 {
        inspect(
            "r:{->7;->tag:false};v<int32>:r",
            |checker, snapshots, point, forward, obs| {
                let port = forward.input;
                match fault {
                    0 => {
                        snapshots.projections.remove(&port);
                    }
                    1 => snapshots.projections.get_mut(&port).unwrap().value = None,
                    2 => {
                        snapshots
                            .projections
                            .get_mut(&port)
                            .unwrap()
                            .value
                            .as_mut()
                            .unwrap()
                            .domain = Domain::boolean(true)
                    }
                    3 | 4 => {
                        for port in [port, Port::Normal(point)] {
                            let row = snapshots.rows.get_mut(&port).unwrap();
                            row.control = None;
                            if fault == 4 {
                                row.before = Value::Missing;
                                row.after = Value::Missing;
                            }
                        }
                    }
                    5 => {
                        snapshots.rows.remove(&port);
                        snapshots.projections.remove(&port);
                        let row = snapshots.rows.get_mut(&Port::Normal(point)).unwrap();
                        row.before = Value::Missing;
                        row.after = Value::Missing;
                        row.control = None;
                    }
                    6 => {
                        obs.scopes.remove(&obs.primaries[&port].block);
                    }
                    _ => unreachable!(),
                }
                snapshots
                    .projected_expression(point, &forward, obs, &mut checker.flow, Span::default())
                    .unwrap();
                assert!(snapshots.expressions[&point].value.is_none(), "{fault}");
            },
        );
    }
}

#[test]
pub(crate) fn projected_forward_publication_reserves_exact_work_and_payload_atomically() {
    for source in [
        "r:{->7;->tag:false};v<int32>:r",
        "r:{->true;->tag:false};v<boolean>:r",
        "r:{->null;->tag:false};v<null>:r",
        "f:(x<int64>){r:{->x;->tag:false};v<int64>:r}",
    ] {
        inspect(source, |checker, snapshots, point, forward, obs| {
            let start = checker.flow.work;
            snapshots
                .projected_expression(point, &forward, obs, &mut checker.flow, Span::default())
                .unwrap();
            let cost = checker.flow.work - start;
            let fact = snapshots.expressions.remove(&point).unwrap();
            for (room, extra, pass) in [
                (fact.weight() - 1, 0, false),
                (fact.weight(), 1, false),
                (fact.weight(), 0, true),
            ] {
                snapshots.parts = room;
                checker.flow.work = crate::flow::MAX_PROOF_WORK - cost + extra;
                checker.flow.full = false;
                let saved = format!("{snapshots:?}");
                let result = snapshots.projected_expression(
                    point,
                    &forward,
                    obs,
                    &mut checker.flow,
                    Span::default(),
                );
                assert_eq!(result.is_ok(), pass);
                if pass {
                    assert_eq!(snapshots.expressions[&point], fact);
                    assert_eq!(snapshots.parts, 0);
                } else {
                    assert!(result.unwrap_err().message.contains("budget"));
                    assert_eq!(format!("{snapshots:?}"), saved);
                }
            }
            checker.flow.work = 0;
            checker.flow.full = false;
            snapshots.parts = MAX_EDGES;
            let saved = format!("{snapshots:?}");
            assert!(
                snapshots
                    .projected_expression(point, &forward, obs, &mut checker.flow, Span::default())
                    .unwrap_err()
                    .message
                    .contains("identity")
            );
            assert_eq!(format!("{snapshots:?}"), saved);
        });
    }
}

#[test]
pub(crate) fn projected_forward_control_accumulates_without_rewriting_source_facts() {
    inspect(
        "r:{->7;->tag:false};v<int32>:r",
        |checker, snapshots, point, mut forward, obs| {
            let saved = format!("{:?}", snapshots.projections);
            forward.control = true;
            snapshots
                .projected_expression(point, &forward, obs, &mut checker.flow, Span::default())
                .unwrap();
            assert!(
                snapshots.expressions[&point]
                    .value
                    .as_ref()
                    .unwrap()
                    .control
            );
            assert_eq!(format!("{:?}", snapshots.projections), saved);
        },
    );
}
