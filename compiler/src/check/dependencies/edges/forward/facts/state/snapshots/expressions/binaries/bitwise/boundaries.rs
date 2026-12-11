use super::super::super::super::capture::tests::capture_with;
use super::super::super::primaries::boundaries::setup as primary_setup;
use super::*;

#[test]
pub(crate) fn direct_bitwise_results_preserve_missing_and_dependent_inputs() {
    let code = r#"bits:@"bits";a<uint8>:(){->3};b<uint8>:(){->5};bits.xor(a(),b())"#;
    for function in [0, 1] {
        for control in [Some(true), None] {
            let (checker, _, _, snapshots) = capture_with(code, |obs| {
                for (port, value) in &mut obs.call_controls {
                    let (
                        _,
                        Effect::Call {
                            function: callee, ..
                        },
                    ) = obs.sources[port]
                    else {
                        panic!()
                    };
                    if *callee == function {
                        *value = control;
                    }
                }
            });
            let point = *checker.binaries.first_key_value().unwrap().0;
            let port = Port::Normal(point);
            let value = snapshots.expressions[&point].value.as_ref();
            assert_eq!(value.map(|value| value.control), control);
            assert_eq!(snapshots.rows[&port].control, control);
            assert!(
                matches!(snapshots.after(port), Some(View::Known(state)) if state.reach != FALSE)
            );
        }
    }
}

#[test]
pub(crate) fn direct_bitwise_results_keep_missing_operation_history_unavailable() {
    let code = r#"bits:@"bits";n<uint8>:3;bits.and(n,5)"#;
    let (mut checker, _, mut reports, mut snapshots) = capture(code);
    let point = *checker.binaries.first_key_value().unwrap().0;
    let (_, Effect::Binary(op)) = reports.effects.get_mut(&point).unwrap() else {
        panic!()
    };
    op.operation = false;
    snapshots.expressions.remove(&point).unwrap();
    snapshots.rows.remove(&Port::Operation(point)).unwrap();
    let row = snapshots.rows.get_mut(&Port::Normal(point)).unwrap();
    row.before = Value::Missing;
    row.after = Value::Missing;
    row.control = None;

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
        None
    );
    assert!(snapshots.expressions[&point].value.is_none());
}

#[test]
pub(crate) fn direct_bitwise_results_exclude_stopped_operations() {
    for code in [
        r#"bits:@"bits";stop<never>:(){@"debug".panic("stop")};bits.or(stop(),1)"#,
        r#"bits:@"bits";stop<never>:(){@"debug".panic("stop")};bits.or(1,stop())"#,
    ] {
        let (checker, _, _, snapshots) = capture(code);
        let (&point, op) = checker.binaries.first_key_value().unwrap();
        assert_eq!(op.plan.primary, [false, false]);
        assert!(!snapshots.rows.contains_key(&Port::Normal(point)));
        assert!(!snapshots.expressions.contains_key(&point), "{code}");
    }
}

#[test]
pub(crate) fn direct_bitwise_results_publish_atomically_at_exact_work_and_storage_limits() {
    let code =
        r#"bits:@"bits";f:(b<boolean>){n<uint8>:=1;|b|n=2;x:bits.or(n,0);c:x;bits.xor(x,c)}"#;
    let (mut checker, _, reports, mut snapshots) = capture(code);
    let (&point, op) = checker.binaries.last_key_value().unwrap();
    let [left, right] = op
        .inputs
        .map(|id| snapshots.expressions[&id].value.as_ref().unwrap());
    assert!(left.origin.is_some());
    assert_eq!(left.origin, right.origin);
    let span = Span::default();
    let zero = Domain::integer(0, &mut checker.flow, span).unwrap();
    let three = Domain::integer(3, &mut checker.flow, span).unwrap();
    let expected = snapshots.expressions.remove(&point).unwrap();
    assert_eq!(
        expected.value.as_ref().unwrap().domain,
        zero.join(&three, &mut checker.flow, span).unwrap()
    );

    let input = observations::BinaryResult {
        point,
        source: &reports.effects[&point],
        control: Some(false),
    };
    let definitions = definitions::Definitions::default();
    let obs = observations::Observations::new(&definitions);
    let start = checker.flow.work;
    snapshots
        .binary_expression(point, &input, &obs, &mut checker.flow, span)
        .unwrap();
    let cost = checker.flow.work - start;
    assert_eq!(snapshots.expressions.remove(&point).unwrap(), expected);
    let weight = expected.weight();

    for (room, short, pass) in [
        (weight - 1, 0, false),
        (weight, 1, false),
        (weight, 0, true),
    ] {
        snapshots.parts = room;
        checker.flow.work = crate::flow::MAX_PROOF_WORK - cost + short;
        checker.flow.full = false;
        let before = format!("{snapshots:?}");
        let result = snapshots.binary_expression(point, &input, &obs, &mut checker.flow, span);
        if pass {
            assert_eq!(result.unwrap(), Some(false));
            assert_eq!(snapshots.expressions[&point], expected);
            assert_eq!(snapshots.room(), 0);
        } else {
            assert!(result.unwrap_err().message.contains("budget"));
            assert_eq!(format!("{snapshots:?}"), before);
        }
    }
}

fn with_projected_pair(
    check: impl FnOnce(&mut Checker, &mut Snapshots, PointId, &mut observations::Observations<'_, '_>),
) {
    primary_setup(PROJECTED_PAIR, |checker, snapshots, port, primary, obs| {
        let Port::Projection { point, .. } = port else {
            panic!()
        };
        snapshots
            .primary_expression(port, &primary, obs, &mut checker.flow, Span::default())
            .unwrap();
        snapshots.parts += snapshots.expressions.remove(&point).unwrap().weight();
        check(checker, snapshots, point, obs);
    });
}

#[test]
pub(crate) fn projected_bitwise_results_preserve_unknown_and_dependent_primary_histories() {
    for step in [0, 1] {
        for cause in 0..3 {
            with_projected_pair(|checker, snapshots, point, obs| {
                let port = Port::Projection { point, step };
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
                            .control = true;
                    }
                    _ => unreachable!(),
                }
                let input = obs.binary_results[&point];
                let span = Span::default();
                let saved = format!("{:?}", snapshots.projections);
                let control = snapshots
                    .binary_expression(point, &input, obs, &mut checker.flow, span)
                    .unwrap();
                assert_eq!(control, (cause == 2).then_some(true));
                let value = snapshots.expressions[&point].value.as_ref();
                if cause == 2 {
                    let value = value.unwrap();
                    assert!(value.control);
                    assert_eq!(
                        value.domain,
                        Domain::integer(-125, &mut checker.flow, span).unwrap()
                    );
                } else {
                    assert!(value.is_none());
                }
                assert_eq!(format!("{:?}", snapshots.projections), saved);
            });
        }
    }
}

#[test]
pub(crate) fn projected_bitwise_results_reject_stale_primaries_without_publication() {
    for step in [0, 1] {
        for fault in 0..3 {
            with_projected_pair(|checker, snapshots, point, obs| {
                let port = Port::Projection { point, step };
                let primary = obs.primaries.get_mut(&port).unwrap();
                match fault {
                    0 => primary.input = checker.binaries[&point].inputs[1 - step],
                    1 => obs.scopes.get_mut(&primary.block).unwrap().scalar.nullable = true,
                    2 => snapshots.rows.get_mut(&port).unwrap().owner += 1,
                    _ => unreachable!(),
                }
                let saved = format!("{snapshots:?}");
                let input = obs.binary_results[&point];
                let error = snapshots
                    .binary_expression(point, &input, obs, &mut checker.flow, Span::default())
                    .unwrap_err();
                assert!(error.message.contains("identity"), "{step}, {fault}");
                assert_eq!(format!("{snapshots:?}"), saved);
            });
        }
    }
}

#[test]
pub(crate) fn projected_bitwise_results_reserve_the_full_transfer_before_publication() {
    with_projected_pair(|checker, snapshots, point, obs| {
        let span = Span::default();
        let input = obs.binary_results[&point];
        let start = checker.flow.work;
        snapshots
            .binary_expression(point, &input, obs, &mut checker.flow, span)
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
            checker.flow.work = crate::flow::MAX_PROOF_WORK - cost + short;
            checker.flow.full = false;
            let saved = format!("{snapshots:?}");
            let result = snapshots.binary_expression(point, &input, obs, &mut checker.flow, span);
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

#[test]
pub(crate) fn projected_bitwise_results_keep_unqualified_and_stopped_inputs_unavailable() {
    for source in [
        r#"bits:@"bits";n<uint8>:7;bits.or({->n;->tag:=true},{->n;->tag:false})"#,
        r#"bits:@"bits";n<uint8>:7;bits.and({->n;->tag:true},{->n;->tag:"cat"})"#,
        r#"bits:@"bits";n<uint8>:7;stop<never>:(){@"debug".panic("stop")};bits.or({->n;->tag:true},stop())"#,
    ] {
        let (checker, _, _, snapshots) = capture(source);
        let (&point, op) = checker.binaries.first_key_value().unwrap();
        assert!(op.plan.primary[0], "{source}");
        assert_eq!(snapshots.projections.len(), 1, "{source}");
        assert!(!snapshots.expressions.contains_key(&point), "{source}");
        if !op.plan.normal[1] {
            assert!(!snapshots.rows.contains_key(&Port::Operation(point)));
            assert!(!snapshots.rows.contains_key(&Port::Normal(point)));
        }
    }
}

#[test]
pub(crate) fn projected_bitwise_results_use_the_declared_domain_for_a_saved_interval() {
    let source = r#"bits:@"bits";f:(n<uint8>){|n<=31|bits.and({->n;->tag:true},3)}"#;
    let (mut checker, _, _, snapshots) = capture(source);
    let (&point, op) = checker
        .binaries
        .iter()
        .find(|(_, op)| op.op == "&")
        .unwrap();
    assert_eq!(op.plan.primary, [true, false]);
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
    let port = Port::Projection { point, step: 0 };
    let operand = snapshots.projections[&port].value.as_ref().unwrap();
    assert_ne!(operand.domain, full);
    assert_eq!(
        snapshots.expressions[&point].value.as_ref().unwrap().domain,
        full
    );
}
