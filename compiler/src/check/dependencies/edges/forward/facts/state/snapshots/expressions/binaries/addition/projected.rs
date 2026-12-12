use super::*;

mod boundaries;

const OVERFLOW: &str = "n<int8>:=127;one<int8>:1;{->n;->tag:false;n=9}+{->one;->tag:true};after:n";

#[test]
pub(crate) fn projected_addition_uses_saved_primaries_in_both_operand_positions() {
    let top = i128::from(u64::MAX);
    for (source, projected, operands, latest, expected) in [
        (
            "n<int8>:=7;v:{->n;->tag:false;n=9}+n;n;v",
            [true, false],
            [7, 9],
            9,
            16,
        ),
        (
            "n<uint64>:=18446744073709551614;row:{->n;->tag:false};copy:row;n=1;v:n+copy;n;v",
            [false, true],
            [1, top - 1],
            1,
            top,
        ),
        (
            "n<int8>:=7;row:{->n;->tag:true};copy:row;n=9;v:copy+{->n;->tag:false;n=11};n;v",
            [true, true],
            [7, 9],
            11,
            16,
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
        let ports = op.operand_ports(point);
        for (port, expected) in ports.into_iter().zip(operands) {
            let saved = snapshots
                .scalar_operand(binary.owner, port, span)
                .unwrap()
                .unwrap();
            assert_eq!(saved.domain, integer(expected), "{source}");
        }

        let result = snapshots.expressions[&point].value.as_ref().unwrap();
        assert_eq!(result.domain, integer(expected), "{source}");
        assert_eq!(result.origin, Some(Origin::Expression(binary.owner, point)));
        assert_eq!((result.local, result.version), (None, None));
        assert_eq!(
            snapshots.after(ports[0]),
            snapshots.before(Port::Entry(op.inputs[1]))
        );
        assert_eq!(
            snapshots.after(ports[1]),
            snapshots.after(Port::Operation(point))
        );
        assert_eq!(
            snapshots.after(ports[1]),
            snapshots.after(Port::Normal(point))
        );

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
pub(crate) fn projected_addition_clips_sums_from_a_saved_interval() {
    let (mut checker, _, _, snapshots) =
        capture("f:(n<int8>){offset<int8>:20;offset+{->n;->tag:false}}");
    let (&point, binary) = checker.binaries.first_key_value().unwrap();
    assert_eq!(binary.plan.primary, [false, true]);

    let span = Span::default();
    let kind = ScalarKind::Int {
        bits: 8,
        signed: true,
    };
    let full = Domain::scalar(kind, &mut checker.flow, span)
        .unwrap()
        .unwrap();
    let projected = &snapshots.projections[&Port::Projection { point, step: 1 }];
    assert_eq!(projected.value.as_ref().unwrap().domain, full);

    let Some(Values::Int(values)) = full.values else {
        panic!()
    };
    let expected = Domain {
        values: values
            .constrain(-108, Ordering::Less, false, &mut checker.flow, span)
            .unwrap()
            .map(Values::Int),
        null: false,
    };
    assert_eq!(
        snapshots.expressions[&point].value.as_ref().unwrap().domain,
        expected
    );
}

#[test]
pub(crate) fn projected_addition_keeps_representable_pairs_from_a_saved_set() {
    let source = "f:(b<boolean>){n<int8>:=126;|b|n=127;row:{->n;->tag:false};n=9;row+1}";
    let (mut checker, _, _, snapshots) = capture(source);
    let (&point, binary) = checker.binaries.first_key_value().unwrap();
    assert_eq!(binary.plan.primary, [true, false]);

    let span = Span::default();
    let low = Domain::integer(126, &mut checker.flow, span).unwrap();
    let high = Domain::integer(127, &mut checker.flow, span).unwrap();
    let projected = &snapshots.projections[&Port::Projection { point, step: 0 }];
    assert_eq!(
        projected.value.as_ref().unwrap().domain,
        low.join(&high, &mut checker.flow, span).unwrap()
    );
    assert_eq!(
        snapshots.expressions[&point].value.as_ref().unwrap().domain,
        high
    );
}

#[test]
pub(crate) fn projected_addition_keeps_saved_histories_when_all_sums_overflow() {
    let (mut checker, _, _, snapshots) = capture(OVERFLOW);
    let (&point, binary) = checker.binaries.first_key_value().unwrap();
    assert_eq!(binary.plan.primary, [true; 2]);
    let span = Span::default();
    for (step, expected) in [127, 1].into_iter().enumerate() {
        let port = Port::Projection { point, step };
        assert!(matches!(snapshots.after(port), Some(View::Known(state)) if state.reach != FALSE));
        assert_eq!(
            snapshots.projections[&port].value.as_ref().unwrap().domain,
            Domain::integer(expected, &mut checker.flow, span).unwrap()
        );
    }
    let operation = snapshots.after(Port::Operation(point));
    let normal = snapshots.after(Port::Normal(point));
    assert!(matches!(operation, Some(View::Known(state)) if state.reach != FALSE));
    assert!(matches!(normal, Some(View::Known(state)) if state.reach == FALSE));
    assert_eq!(
        operation,
        snapshots.after(Port::Projection { point, step: 1 })
    );

    let result = snapshots.expressions[&point].value.as_ref().unwrap();
    assert_eq!(result.domain, Domain::BOTTOM);
    assert_eq!(result.origin, None);
    let read = checker.local_reads.last_key_value().unwrap().0;
    assert_eq!(
        snapshots.expressions[read].value.as_ref().unwrap().domain,
        Domain::BOTTOM
    );
}
