use super::*;

#[test]
pub(crate) fn projected_subtraction_uses_saved_primaries_in_operand_order() {
    let top = i128::from(u64::MAX);
    for (source, projected, operands, latest) in [
        (
            "n<int8>:=7;v:{->n;->tag:false;n=9}-n;n;v",
            [true, false],
            [7, 9],
            9,
        ),
        (
            "n<uint64>:=18446744073709551614;row:{->n;->tag:false};copy:row;n=18446744073709551615;v:n-copy;n;v",
            [false, true],
            [top, top - 1],
            top,
        ),
        (
            "n<int8>:=7;row:{->n;->tag:true};copy:row;n=9;v:copy-{->n;->tag:false;n=11};n;v",
            [true, true],
            [7, 9],
            11,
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
            integer(operands[0] - operands[1]),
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
pub(crate) fn projected_subtraction_clips_difference_hulls_in_operand_order() {
    for (source, step, bound, order) in [
        (
            "f:(n<int8>){{->n;->tag:false}-20}",
            0,
            107,
            Ordering::Greater,
        ),
        (
            "f:(n<int8>){offset<int8>:20;offset-{->n;->tag:false}}",
            1,
            -107,
            Ordering::Less,
        ),
    ] {
        let (mut checker, _, _, snapshots) = capture(source);
        let (&point, binary) = checker.binaries.first_key_value().unwrap();
        assert_eq!(binary.plan.primary, [step == 0, step == 1]);

        let span = Span::default();
        let kind = ScalarKind::Int {
            bits: 8,
            signed: true,
        };
        let full = Domain::scalar(kind, &mut checker.flow, span)
            .unwrap()
            .unwrap();
        let projection = &snapshots.projections[&Port::Projection { point, step }];
        assert_eq!(projection.value.as_ref().unwrap().domain, full);

        let Some(Values::Int(values)) = full.values else {
            panic!()
        };
        let expected = Domain {
            values: values
                .constrain(bound, order, false, &mut checker.flow, span)
                .unwrap()
                .map(Values::Int),
            null: false,
        };
        assert_eq!(
            snapshots.expressions[&point].value.as_ref().unwrap().domain,
            expected
        );
    }
}

#[test]
pub(crate) fn projected_subtraction_keeps_representable_pairs_from_a_saved_set() {
    let source = "f:(b<boolean>){n<int8>:=-128;|b|n=-127;row:{->n;->tag:false};n=9;row-1}";
    let (mut checker, _, _, snapshots) = capture(source);
    let (&point, binary) = checker.binaries.first_key_value().unwrap();
    assert_eq!(binary.plan.primary, [true, false]);

    let span = Span::default();
    let low = Domain::integer(-128, &mut checker.flow, span).unwrap();
    let high = Domain::integer(-127, &mut checker.flow, span).unwrap();
    let projected = &snapshots.projections[&Port::Projection { point, step: 0 }];
    assert_eq!(
        projected.value.as_ref().unwrap().domain,
        low.join(&high, &mut checker.flow, span).unwrap()
    );
    assert_eq!(
        snapshots.expressions[&point].value.as_ref().unwrap().domain,
        low
    );
}

#[test]
pub(crate) fn projected_subtraction_keeps_saved_histories_when_all_differences_overflow() {
    for (source, projected, operands, expected) in [
        (
            "n<int8>:=127;neg<int8>:-1;{->n;->tag:false;n=9}-{->neg;->tag:true};after:n",
            [true, true],
            [127, -1],
            Domain::BOTTOM,
        ),
        (
            "f:(b<boolean>){n<uint64>:=1;row:{->n;->tag:false};n=0;|b|n-row;after:b}",
            [false, true],
            [0, 1],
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
