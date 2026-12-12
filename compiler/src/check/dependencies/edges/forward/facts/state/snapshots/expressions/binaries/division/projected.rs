use super::*;

#[test]
pub(crate) fn projected_division_uses_saved_primaries_in_operand_order() {
    let top = i128::from(u64::MAX);
    for (source, projected, operands, latest) in [
        (
            "n<int8>:=-7;v:{->n;->tag:false;n=2}/n;n;v",
            [true, false],
            [-7, 2],
            2,
        ),
        (
            "n<uint64>:=2;row:{->n;->tag:false};copy:row;n=18446744073709551615;v:n/copy;n;v",
            [false, true],
            [top, 2],
            top,
        ),
        (
            "n<int8>:=9;row:{->n;->tag:true};copy:row;n=-2;v:copy/{->n;->tag:false;n=7};n;v",
            [true, true],
            [9, -2],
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
            integer(operands[0] / operands[1]),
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
pub(crate) fn projected_division_keeps_only_representable_quotients_from_saved_sets() {
    for (source, step, candidates, expected) in [
        (
            "f:(b<boolean>){n<int8>:=-128;|b|n=-127;row:{->n;->tag:false};n=9;row/ -1}",
            0,
            [-128, -127],
            127,
        ),
        (
            "f:(b<boolean>){d<int8>:=2;|b|d=0;row:{->d;->tag:false};d=1;n<int8>:-7;n/row}",
            1,
            [0, 2],
            -3,
        ),
    ] {
        let (mut checker, _, _, snapshots) = capture(source);
        let (&point, binary) = checker.binaries.first_key_value().unwrap();
        assert_eq!(binary.plan.primary, [step == 0, step == 1]);

        let span = Span::default();
        let mut integer = |n| Domain::integer(n, &mut checker.flow, span).unwrap();
        let [low, high] = candidates.map(&mut integer);
        let expected = integer(expected);
        let projection = &snapshots.projections[&Port::Projection { point, step }];
        assert_eq!(
            projection.value.as_ref().unwrap().domain,
            low.join(&high, &mut checker.flow, span).unwrap()
        );
        assert_eq!(
            snapshots.expressions[&point].value.as_ref().unwrap().domain,
            expected
        );
    }
}

#[test]
pub(crate) fn projected_division_uses_full_declared_domains_for_interval_inputs() {
    for (source, step, bits, signed) in [
        ("f:(n<int8>){{->n;->tag:false}/2}", 0, 8, true),
        (
            "f:(d<uint64>){n<uint64>:42;n/{->d;->tag:false}}",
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
pub(crate) fn projected_division_keeps_saved_histories_when_all_quotients_fail() {
    for (source, projected, operands, expected) in [
        (
            "n<int8>:=-128;neg<int8>:-1;{->n;->tag:false;n=9}/{->neg;->tag:true};after:n",
            [true, true],
            [-128, -1],
            Domain::BOTTOM,
        ),
        (
            "f:(b<boolean>){d<uint64>:=0;row:{->d;->tag:false};d=1;|b|d/row;after:b}",
            [false, true],
            [1, 0],
            Domain::boolean(false),
        ),
    ] {
        let (mut checker, _, reports, snapshots) = capture(source);
        let (&point, binary) = checker.binaries.first_key_value().unwrap();
        let (_, Effect::Binary(op)) = &reports.effects[&point] else {
            panic!()
        };
        assert_eq!(op.plan.primary, projected);
        let ports = op.operand_ports(point);
        let span = Span::default();
        for (port, expected) in ports.into_iter().zip(operands) {
            assert!(
                matches!(snapshots.after(port), Some(View::Known(state)) if state.reach != FALSE)
            );
            let saved = snapshots
                .scalar_operand(binary.owner, port, span)
                .unwrap()
                .unwrap();
            assert_eq!(
                saved.domain,
                Domain::integer(expected, &mut checker.flow, span).unwrap()
            );
        }

        let operation = snapshots.after(Port::Operation(point));
        let normal = snapshots.after(Port::Normal(point));
        assert_eq!(operation, snapshots.after(ports[1]));
        assert!(matches!(operation, Some(View::Known(state)) if state.reach != FALSE));
        assert!(matches!(normal, Some(View::Known(state)) if state.reach == FALSE));

        let result = snapshots.expressions[&point].value.as_ref().unwrap();
        assert_eq!(result.domain, Domain::BOTTOM);
        assert_eq!(result.origin, None);
        let read = checker.local_reads.last_key_value().unwrap().0;
        assert_eq!(
            snapshots.expressions[read].value.as_ref().unwrap().domain,
            expected
        );
    }
}
