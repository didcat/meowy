use super::super::super::super::capture::tests::capture_with;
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
pub(crate) fn direct_bitwise_results_exclude_projected_and_stopped_operations() {
    for (code, primary, returns) in [
        (
            r#"bits:@"bits";bits.or({n<uint8>:7;->n;->tag:true},1)"#,
            true,
            true,
        ),
        (
            r#"bits:@"bits";stop<never>:(){@"debug".panic("stop")};bits.or(stop(),1)"#,
            false,
            false,
        ),
        (
            r#"bits:@"bits";stop<never>:(){@"debug".panic("stop")};bits.or(1,stop())"#,
            false,
            false,
        ),
    ] {
        let (checker, _, _, snapshots) = capture(code);
        let (&point, op) = checker.binaries.first_key_value().unwrap();
        assert_eq!(op.plan.primary, [primary, false]);
        assert_eq!(snapshots.rows.contains_key(&Port::Normal(point)), returns);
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
