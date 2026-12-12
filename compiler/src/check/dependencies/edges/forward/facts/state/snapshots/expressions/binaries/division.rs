use super::super::super::capture::tests::capture;
use super::*;
use crate::check::dependencies::ScalarKind;

mod projected;

#[test]
pub(crate) fn checked_division_uses_the_saved_values_across_right_operand_writes() {
    let (mut checker, _, _, snapshots) =
        capture("f:(b<boolean>){n<int8>:=-7;d<int8>:=2;|b|d=0;r:n/{->d;n=11;d=-2};n;d;r}");
    let (&point, op) = checker.binaries.first_key_value().unwrap();
    let value = |point| snapshots.expressions[&point].value.as_ref().unwrap();
    let [left, right] = op.inputs.map(value);
    let result = value(point);

    let span = Span::default();
    let zero = Domain::integer(0, &mut checker.flow, span).unwrap();
    let two = Domain::integer(2, &mut checker.flow, span).unwrap();
    assert_eq!(
        left.domain,
        Domain::integer(-7, &mut checker.flow, span).unwrap()
    );
    assert_eq!(
        right.domain,
        zero.join(&two, &mut checker.flow, span).unwrap()
    );
    assert_eq!(
        result.domain,
        Domain::integer(-3, &mut checker.flow, span).unwrap()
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
    for expected in [-2, 11] {
        assert_eq!(
            value(*reads.next().unwrap()).domain,
            Domain::integer(expected, &mut checker.flow, span).unwrap()
        );
    }
}

#[test]
pub(crate) fn checked_division_publishes_full_declared_domains_with_interval_inputs() {
    for (source, bits, signed) in [
        ("f:(n<int8>){n/2}", 8, true),
        ("f:(d<uint64>){1/d}", 64, false),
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
pub(crate) fn checked_division_stops_only_the_normal_successor_for_invalid_finite_pairs() {
    for (source, expected) in [
        ("n<int8>:=-128;n/{n=9;->-1};after:n", Domain::BOTTOM),
        (
            "f:(b<boolean>){n<uint64>:=1;|b|n/0;after:b}",
            Domain::boolean(false),
        ),
    ] {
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
            expected
        );
    }
}
