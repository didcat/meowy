use super::*;

#[test]
pub(crate) fn projected_remainder_uses_saved_primaries_in_operand_order() {
    let top = i128::from(u64::MAX);
    for (source, projected, operands, latest) in [
        (
            "n<int8>:=-7;v:{->n;->tag:false;n=2}%n;n;v",
            [true, false],
            [-7, 2],
            2,
        ),
        (
            "n<uint64>:=2;row:{->n;->tag:false};copy:row;n=18446744073709551615;v:n%copy;n;v",
            [false, true],
            [top, 2],
            top,
        ),
        (
            "n<int8>:=-9;row:{->n;->tag:true};copy:row;n=-4;v:copy%{->n;->tag:false;n=7};n;v",
            [true, true],
            [-9, -4],
            7,
        ),
    ] {
        let (mut checker, _, reports, snapshots) = capture(source);
        let (&point, binary) = checker.binaries.first_key_value().unwrap();
        let (_, Effect::Binary(op)) = &reports.effects[&point] else {
            panic!()
        };
        assert!(op.plan.checked && op.checked_integer().is_some());
        assert_eq!(op.plan.primary, projected, "{source}");
        assert_eq!(op.projected, projected, "{source}");

        let span = Span::default();
        let mut integer = |n| Domain::integer(n, &mut checker.flow, span).unwrap();
        let [left, right] = op.operand_ports(point);
        for (port, expected) in [left, right].into_iter().zip(operands) {
            let saved = snapshots
                .scalar_operand(binary.owner, port, span)
                .unwrap()
                .unwrap();
            assert_eq!(saved.domain, integer(expected), "{source}");
        }

        let result = snapshots.expressions[&point].value.as_ref().unwrap();
        assert_eq!(
            result.domain,
            integer(operands[0] % operands[1]),
            "{source}"
        );
        assert_eq!(result.origin, Some(Origin::Expression(binary.owner, point)));
        assert_eq!((result.local, result.version), (None, None));
        assert_eq!(
            snapshots.after(left),
            snapshots.before(Port::Entry(op.inputs[1]))
        );
        assert_eq!(
            snapshots.after(right),
            snapshots.after(Port::Operation(point))
        );
        assert_eq!(snapshots.after(right), snapshots.after(Port::Normal(point)));

        let mut reads = checker.local_reads.keys().rev();
        let saved = snapshots.expressions[reads.next().unwrap()]
            .value
            .as_ref()
            .unwrap();
        let current = snapshots.expressions[reads.next().unwrap()]
            .value
            .as_ref()
            .unwrap();
        assert_eq!(
            (&saved.domain, saved.origin),
            (&result.domain, result.origin)
        );
        assert_eq!(current.domain, integer(latest));
    }
}

#[test]
pub(crate) fn projected_remainder_keeps_zero_for_signed_minimum_with_a_nonzero_divisor() {
    let source = concat!(
        "f:(b<boolean>){n<int64>:=-9223372036854775808;d<int64>:=-1;|b|d=0;",
        "row:{->d;->tag:false};d=1;{->n;->tag:true;n=9}%row}"
    );
    let (mut checker, _, _, snapshots) = capture(source);
    let (&point, binary) = checker.binaries.first_key_value().unwrap();
    assert_eq!(binary.plan.primary, [true; 2]);

    let span = Span::default();
    let min = Domain::integer(i128::from(i64::MIN), &mut checker.flow, span).unwrap();
    let negative = Domain::integer(-1, &mut checker.flow, span).unwrap();
    let zero = Domain::integer(0, &mut checker.flow, span).unwrap();
    for (step, expected) in [min, negative.join(&zero, &mut checker.flow, span).unwrap()]
        .into_iter()
        .enumerate()
    {
        let saved = &snapshots.projections[&Port::Projection { point, step }];
        assert_eq!(saved.value.as_ref().unwrap().domain, expected);
    }
    assert_eq!(
        snapshots.expressions[&point].value.as_ref().unwrap().domain,
        zero
    );
    let normal = snapshots.after(Port::Normal(point));
    assert!(matches!(normal, Some(View::Known(state)) if state.reach != FALSE));
}

#[test]
pub(crate) fn projected_remainder_uses_full_declared_domains_for_interval_inputs() {
    for (source, step, bits, signed) in [
        ("f:(n<int8>){{->n;->tag:false}%2}", 0, 8, true),
        (
            "f:(d<uint64>){n<uint64>:42;n%{->d;->tag:false}}",
            1,
            64,
            false,
        ),
    ] {
        let (mut checker, _, _, snapshots) = capture(source);
        let (&point, binary) = checker.binaries.first_key_value().unwrap();
        assert_eq!(binary.plan.primary, [step == 0, step == 1]);
        let full = Domain::scalar(
            ScalarKind::Int { bits, signed },
            &mut checker.flow,
            Span::default(),
        )
        .unwrap()
        .unwrap();
        let saved = &snapshots.projections[&Port::Projection { point, step }];
        assert_eq!(saved.value.as_ref().unwrap().domain, full);
        assert_eq!(
            snapshots.expressions[&point].value.as_ref().unwrap().domain,
            full
        );
    }
}

#[test]
pub(crate) fn projected_remainder_keeps_saved_histories_when_all_divisors_are_zero() {
    let source = "f:(b<boolean>){d<uint64>:=0;row:{->d;->tag:false};d=1;|b|{->d;->tag:true;d=9}%row;after:b}";
    let (mut checker, _, _, snapshots) = capture(source);
    let (&point, op) = checker.binaries.first_key_value().unwrap();
    assert_eq!(op.plan.primary, [true; 2]);

    let span = Span::default();
    for (step, expected) in [1, 0].into_iter().enumerate() {
        let port = Port::Projection { point, step };
        assert!(matches!(snapshots.after(port), Some(View::Known(state)) if state.reach != FALSE));
        assert_eq!(
            snapshots.projections[&port].value.as_ref().unwrap().domain,
            Domain::integer(expected, &mut checker.flow, span).unwrap()
        );
    }
    let operation = snapshots.after(Port::Operation(point));
    let normal = snapshots.after(Port::Normal(point));
    assert_eq!(
        operation,
        snapshots.after(Port::Projection { point, step: 1 })
    );
    assert!(matches!(operation, Some(View::Known(state)) if state.reach != FALSE));
    assert!(matches!(normal, Some(View::Known(state)) if state.reach == FALSE));

    let result = snapshots.expressions[&point].value.as_ref().unwrap();
    assert_eq!(result.domain, Domain::BOTTOM);
    assert_eq!(result.origin, None);
    let read = checker.local_reads.last_key_value().unwrap().0;
    assert_eq!(
        snapshots.expressions[read].value.as_ref().unwrap().domain,
        Domain::boolean(false)
    );
}
