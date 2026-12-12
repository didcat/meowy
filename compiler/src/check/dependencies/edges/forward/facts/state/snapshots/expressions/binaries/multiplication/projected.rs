use super::*;

#[test]
pub(crate) fn projected_multiplication_uses_saved_primaries_across_writes() {
    let top = i128::from(u64::MAX);
    for (source, projected, operands, latest) in [
        (
            "n<int8>:=-7;v:{->n;->tag:false;n=9}*n;n;v",
            [true, false],
            [-7, 9],
            9,
        ),
        (
            "n<uint64>:=18446744073709551615;row:{->n;->tag:false};copy:row;n=1;v:n*copy;n;v",
            [false, true],
            [1, top],
            1,
        ),
        (
            "n<int8>:=7;row:{->n;->tag:true};copy:row;n=9;v:copy*{->n;->tag:false;n=11};n;v",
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
            integer(operands[0] * operands[1]),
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
pub(crate) fn projected_multiplication_keeps_the_representable_uint64_product() {
    let source = concat!(
        "f:(b<boolean>){n<uint64>:=1;|b|n=18446744073709551615;",
        "row:{->n;->tag:false};n=9;factor<uint64>:18446744073709551615;row*{->factor;->tag:true}}"
    );
    let (mut checker, _, _, snapshots) = capture(source);
    let (&point, binary) = checker.binaries.first_key_value().unwrap();
    assert_eq!(binary.plan.primary, [true; 2]);

    let span = Span::default();
    let one = Domain::integer(1, &mut checker.flow, span).unwrap();
    let max = Domain::integer(i128::from(u64::MAX), &mut checker.flow, span).unwrap();
    for (step, expected) in [
        one.join(&max, &mut checker.flow, span).unwrap(),
        max.clone(),
    ]
    .into_iter()
    .enumerate()
    {
        let primary = &snapshots.projections[&Port::Projection { point, step }];
        assert_eq!(primary.value.as_ref().unwrap().domain, expected);
    }
    assert_eq!(
        snapshots.expressions[&point].value.as_ref().unwrap().domain,
        max
    );
}

#[test]
pub(crate) fn projected_multiplication_clips_a_signed_interval_product() {
    let source = "f:(n<int8>){factor<int8>:-2;|n>=0|factor*{->n;->tag:false}}";
    let (mut checker, _, _, snapshots) = capture(source);
    let (&point, op) = checker
        .binaries
        .iter()
        .find(|(_, op)| op.op == "*")
        .unwrap();
    assert_eq!(op.plan.primary, [false, true]);

    let span = Span::default();
    let kind = ScalarKind::Int {
        bits: 8,
        signed: true,
    };
    let full = Domain::scalar(kind, &mut checker.flow, span)
        .unwrap()
        .unwrap();
    let Some(Values::Int(values)) = full.values else {
        panic!()
    };
    let primary = &snapshots.projections[&Port::Projection { point, step: 1 }];
    assert_eq!(
        primary.value.as_ref().unwrap().domain.values,
        values
            .constrain(0, Ordering::Less, false, &mut checker.flow, span)
            .unwrap()
            .map(Values::Int)
    );
    assert_eq!(
        snapshots.expressions[&point].value.as_ref().unwrap().domain,
        Domain {
            values: values
                .constrain(0, Ordering::Greater, false, &mut checker.flow, span)
                .unwrap()
                .map(Values::Int),
            null: false,
        }
    );
}

#[test]
pub(crate) fn projected_multiplication_clips_wide_uint64_intervals_and_stops_on_overflow() {
    let top = i128::from(u64::MAX);
    for (lower, overflow) in [(1, false), (2, true)] {
        let code = format!(
            "f:(n<uint64>){{factor<uint64>:{top};|n>={lower}|factor*{{->n;->tag:false}};after:n}}"
        );
        let (mut checker, _, _, snapshots) = capture(&code);
        let (&point, op) = checker
            .binaries
            .iter()
            .find(|(_, op)| op.op == "*")
            .unwrap();
        assert_eq!(op.plan.primary, [false, true]);
        let projection = Port::Projection { point, step: 1 };
        let span = Span::default();
        let full = Domain::scalar(
            ScalarKind::Int {
                bits: 64,
                signed: false,
            },
            &mut checker.flow,
            span,
        )
        .unwrap()
        .unwrap();
        let Some(Values::Int(values)) = full.values else {
            panic!()
        };
        let saved = snapshots.projections[&projection].value.as_ref().unwrap();
        assert_eq!(
            saved.domain,
            Domain {
                values: values
                    .constrain(lower, Ordering::Less, false, &mut checker.flow, span)
                    .unwrap()
                    .map(Values::Int),
                null: false,
            }
        );

        let operation = snapshots.after(Port::Operation(point));
        let normal = snapshots.after(Port::Normal(point));
        assert_eq!(operation, snapshots.after(projection));
        assert!(matches!(operation, Some(View::Known(state)) if state.reach != FALSE));
        assert!(matches!(normal, Some(View::Known(state)) if (state.reach == FALSE) == overflow));

        let result = snapshots.expressions[&point].value.as_ref().unwrap();
        let expected = if overflow {
            Domain::BOTTOM
        } else {
            Domain::integer(top, &mut checker.flow, span).unwrap()
        };
        assert_eq!(result.domain, expected);
        assert_eq!(
            result.origin,
            (!overflow).then_some(Origin::Expression(op.owner, point))
        );
    }
}
