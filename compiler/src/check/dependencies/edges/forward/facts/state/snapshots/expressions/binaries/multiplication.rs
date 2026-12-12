use super::super::super::capture::tests::capture;
use super::*;
use crate::check::dependencies::ScalarKind;
use domain::Values;
use std::cmp::Ordering;

mod projected;

#[test]
pub(crate) fn checked_multiplication_uses_saved_operands_in_evaluation_order() {
    let max = i128::from(u64::MAX);
    for (ty, low, high, factor, product) in
        [("int8", -65, -64, 2, -128), ("uint64", 0, max, max, 0)]
    {
        let source = format!(
            "f:(b<boolean>){{n<{ty}>:={low};|b|n={high};k<{ty}>:{factor};saved:n*{{n=9;->k}};n;saved}}"
        );
        let (mut checker, _, reports, snapshots) = capture(&source);
        let (&point, binary) = checker.binaries.first_key_value().unwrap();
        let (_, Effect::Binary(op)) = &reports.effects[&point] else {
            panic!()
        };
        assert!(op.plan.checked && op.checked_integer().is_some());

        let span = Span::default();
        let low = Domain::integer(low, &mut checker.flow, span).unwrap();
        let high = Domain::integer(high, &mut checker.flow, span).unwrap();
        let left = low.join(&high, &mut checker.flow, span).unwrap();
        let right = Domain::integer(factor, &mut checker.flow, span).unwrap();
        let expected = Domain::integer(product, &mut checker.flow, span).unwrap();
        let [saved_left, saved_right] = op
            .inputs
            .map(|id| snapshots.expressions[&id].value.as_ref().unwrap());
        let result = snapshots.expressions[&point].value.as_ref().unwrap();
        assert_eq!((&saved_left.domain, &saved_right.domain), (&left, &right));
        assert_eq!(result.domain, expected);
        assert_eq!(result.origin, Some(Origin::Expression(binary.owner, point)));
        assert_eq!((result.local, result.version), (None, None));
        assert_eq!(
            snapshots.after(Port::Operation(point)),
            snapshots.after(Port::Normal(point))
        );

        let mut reads = checker.local_reads.keys().rev();
        let saved = snapshots.expressions[reads.next().unwrap()]
            .value
            .as_ref()
            .unwrap();
        let latest = snapshots.expressions[reads.next().unwrap()]
            .value
            .as_ref()
            .unwrap();
        assert_eq!((&saved.domain, saved.origin), (&expected, result.origin));
        assert_eq!(
            latest.domain,
            Domain::integer(9, &mut checker.flow, span).unwrap()
        );
    }
}

#[test]
pub(crate) fn checked_multiplication_publishes_a_clipped_hull_after_guard_refinement() {
    let (mut checker, _, _, snapshots) = capture("f:(n<int8>){|n>=0|n * -2}");
    let (&point, _) = checker
        .binaries
        .iter()
        .find(|(_, op)| op.op == "*")
        .unwrap();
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
    let expected = Domain {
        values: values
            .constrain(0, Ordering::Greater, false, &mut checker.flow, span)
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
pub(crate) fn checked_multiplication_stops_only_the_overflowing_normal_successor() {
    for (source, expected) in [
        ("n<int8>:=-128;n*{n=9;->-1};after:n", Domain::BOTTOM),
        (
            "f:(b<boolean>){n<uint64>:=18446744073709551615;|b|n*n;after:b}",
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
        assert_eq!(normal, snapshots.before(Port::Normal(point)));

        let read = checker.local_reads.last_key_value().unwrap().0;
        assert_eq!(
            snapshots.expressions[read].value.as_ref().unwrap().domain,
            expected
        );
    }
}
