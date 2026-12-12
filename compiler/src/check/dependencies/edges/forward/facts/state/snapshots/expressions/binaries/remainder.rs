use super::super::super::capture::tests::capture;
use super::*;
use crate::check::dependencies::ScalarKind;

mod projected;

#[test]
pub(crate) fn checked_remainder_uses_saved_operands_across_right_operand_writes() {
    for (ty, dividend, divisor, rem) in
        [("int8", -7, -3, -1), ("int64", i128::from(i64::MIN), -1, 0)]
    {
        let code = format!(
            "f:(b<boolean>){{n<{ty}>:={dividend};d<{ty}>:={divisor};|b|d=0;r:n%{{->d;n=8;d=4}};n;d;r}}"
        );
        let (mut checker, _, _, snapshots) = capture(&code);
        let (&point, op) = checker.binaries.first_key_value().unwrap();
        let value = |point| snapshots.expressions[&point].value.as_ref().unwrap();
        let [left, right] = op.inputs.map(value);
        let result = value(point);

        let span = Span::default();
        let zero = Domain::integer(0, &mut checker.flow, span).unwrap();
        let divisor = Domain::integer(divisor, &mut checker.flow, span).unwrap();
        assert_eq!(
            left.domain,
            Domain::integer(dividend, &mut checker.flow, span).unwrap()
        );
        assert_eq!(
            right.domain,
            zero.join(&divisor, &mut checker.flow, span).unwrap()
        );
        assert_eq!(
            result.domain,
            Domain::integer(rem, &mut checker.flow, span).unwrap()
        );
        assert_eq!(result.origin, Some(Origin::Expression(op.owner, point)));
        assert_eq!((result.local, result.version), (None, None));
        assert_eq!(
            snapshots.after(Port::Operation(point)),
            snapshots.after(Port::Normal(point))
        );

        let mut reads = checker.local_reads.keys().rev();
        let copy = value(*reads.next().unwrap());
        assert_eq!((&copy.domain, copy.origin), (&result.domain, result.origin));
        for expected in [4, 8] {
            assert_eq!(
                value(*reads.next().unwrap()).domain,
                Domain::integer(expected, &mut checker.flow, span).unwrap()
            );
        }
    }
}

#[test]
pub(crate) fn checked_remainder_publishes_full_declared_domains_with_interval_inputs() {
    for (source, bits, signed) in [
        ("f:(n<int8>){n%3}", 8, true),
        ("f:(d<uint64>){42%d}", 64, false),
    ] {
        let (mut checker, _, _, snapshots) = capture(source);
        let point = *checker.binaries.first_key_value().unwrap().0;
        let full = Domain::scalar(
            ScalarKind::Int { bits, signed },
            &mut checker.flow,
            Span::default(),
        )
        .unwrap()
        .unwrap();
        assert_eq!(
            snapshots.expressions[&point].value.as_ref().unwrap().domain,
            full
        );
    }
}

#[test]
pub(crate) fn checked_remainder_stops_only_the_normal_successor_for_a_finite_zero_divisor() {
    let source = "f:(b<boolean>){n<uint64>:=18446744073709551615;|b|n%{n=9;->0};after:b}";
    let (checker, _, _, snapshots) = capture(source);
    let (&point, op) = checker.binaries.first_key_value().unwrap();
    let value = snapshots.expressions[&point].value.as_ref().unwrap();
    assert_eq!(value.domain, Domain::BOTTOM);
    assert_eq!(value.origin, None);
    assert!(!value.control);

    let operation = snapshots.after(Port::Operation(point));
    let normal = snapshots.after(Port::Normal(point));
    assert!(matches!(operation, Some(View::Known(state)) if state.reach != FALSE));
    assert!(matches!(normal, Some(View::Known(state)) if state.reach == FALSE));
    assert_eq!(operation, snapshots.after(Port::Normal(op.inputs[1])));

    let read = checker.local_reads.last_key_value().unwrap().0;
    assert_eq!(
        snapshots.expressions[read].value.as_ref().unwrap().domain,
        Domain::boolean(false)
    );
}
