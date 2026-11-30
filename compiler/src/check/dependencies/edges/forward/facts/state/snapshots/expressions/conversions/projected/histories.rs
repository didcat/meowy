use super::super::boundaries::setup;
use super::*;

pub(super) const SOURCE: &str = "x:=7;r:{->x;->tag:false};v<int32><null>:r";

#[test]
pub(crate) fn projected_nullable_publication_rejects_stale_identity_atomically() {
    use Fault::*;
    #[derive(Clone, Copy, Debug)]
    enum Fault {
        Owner,
        Producer,
        ScopeType,
        SourceControl,
        RowState,
        RowControl,
        Local,
        Version,
    }

    for fault in [
        Owner,
        Producer,
        ScopeType,
        SourceControl,
        RowState,
        RowControl,
        Local,
        Version,
    ] {
        setup(SOURCE, |checker, snapshots, point, source, obs| {
            let port = Port::Projection { point, step: 0 };
            let primary = obs.primaries.get_mut(&port).unwrap();
            let value = snapshots
                .projections
                .get_mut(&port)
                .unwrap()
                .value
                .as_mut()
                .unwrap();
            match fault {
                Owner => primary.owner += 1,
                Producer => primary.input = point,
                ScopeType => {
                    obs.scopes.get_mut(&primary.block).unwrap().scalar.kind = ScalarKind::Bool
                }
                SourceControl => primary.control = !primary.control,
                RowState => snapshots.rows.get_mut(&port).unwrap().before = Value::Missing,
                RowControl => snapshots.rows.get_mut(&port).unwrap().control = None,
                Local => value.local = Some(0),
                Version => {
                    let version = snapshots
                        .expressions
                        .values()
                        .find_map(|fact| fact.value.as_ref()?.version)
                        .unwrap();
                    value.version = Some(version);
                }
            }

            let saved = format!("{snapshots:?}");
            let error = snapshots
                .converted_expression(point, source, obs, &mut checker.flow, Span::default())
                .unwrap_err();
            assert!(error.message.contains("identity"), "{fault:?}");
            assert_eq!(format!("{snapshots:?}"), saved);
        });
    }
}

#[test]
pub(crate) fn projected_nullable_publication_keeps_incomplete_histories_unavailable() {
    use Missing::*;
    #[derive(Clone, Copy, Debug)]
    enum Missing {
        Scope,
        Fact,
        Operation,
        Control,
        CompatibleDomain,
    }

    for missing in [Scope, Fact, Operation, Control, CompatibleDomain] {
        setup(SOURCE, |checker, snapshots, point, source, obs| {
            let port = Port::Projection { point, step: 0 };
            match missing {
                Scope => {
                    obs.scopes.remove(&obs.primaries[&port].block);
                }
                Fact => {
                    snapshots.projections.remove(&port);
                }
                Operation => {
                    let Effect::Coercion(op) = &mut source.1 else {
                        panic!()
                    };
                    op.operation = false;
                    snapshots.rows.remove(&Port::Operation(point));
                    let result = snapshots.rows.get_mut(&Port::Normal(point)).unwrap();
                    result.before = Value::Missing;
                    result.after = Value::Missing;
                    result.control = None;
                }
                Control => {
                    for stage in [port, Port::Operation(point), Port::Normal(point)] {
                        snapshots.rows.get_mut(&stage).unwrap().control = None;
                    }
                }
                CompatibleDomain => {
                    snapshots
                        .projections
                        .get_mut(&port)
                        .unwrap()
                        .value
                        .as_mut()
                        .unwrap()
                        .domain = Domain::NULL;
                }
            }
            snapshots
                .converted_expression(point, source, obs, &mut checker.flow, Span::default())
                .unwrap();
            assert!(snapshots.expressions[&point].value.is_none(), "{missing:?}");
        });
    }
}

#[test]
pub(crate) fn projected_nullable_results_accumulate_saved_operation_and_completion_control() {
    for (saved, operation, completion) in [
        (false, false, false),
        (true, false, false),
        (false, true, false),
        (false, false, true),
    ] {
        setup(SOURCE, |checker, snapshots, point, source, obs| {
            let port = Port::Projection { point, step: 0 };
            let Effect::Coercion(op) = &mut source.1 else {
                panic!()
            };
            op.control = operation;
            obs.primaries.get_mut(&port).unwrap().control = operation;
            snapshots
                .projections
                .get_mut(&port)
                .unwrap()
                .value
                .as_mut()
                .unwrap()
                .control = saved;
            for stage in [port, Port::Operation(point), Port::Normal(point)] {
                snapshots.rows.get_mut(&stage).unwrap().control = Some(completion);
            }
            let history = format!("{:?}{:?}", snapshots.projections, snapshots.rows);
            snapshots
                .converted_expression(point, source, obs, &mut checker.flow, Span::default())
                .unwrap();
            let value = snapshots.expressions[&point].value.as_ref().unwrap();
            assert_eq!(value.control, saved || operation || completion);
            assert_eq!(
                format!("{:?}{:?}", snapshots.projections, snapshots.rows),
                history
            );
        });
    }
}
