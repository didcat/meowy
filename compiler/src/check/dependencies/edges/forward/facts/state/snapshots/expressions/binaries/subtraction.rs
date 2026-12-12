use super::super::super::capture::tests::capture;
use super::*;
use crate::check::dependencies::ScalarKind;
use domain::Values;
use std::cmp::Ordering;

mod projected;

#[test]
pub(crate) fn checked_subtraction_uses_the_left_value_saved_before_the_right_write() {
    for (ty, low, high, offset, difference) in [
        ("int8", -128, -127, 1, -128),
        ("uint64", 0, i128::from(u64::MAX), i128::from(u64::MAX), 0),
    ] {
        let source = format!(
            "f:(b<boolean>){{n<{ty}>:={low};|b|n={high};saved:n-{{n=9;->{offset}}};n;saved}}"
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
        let expected = Domain::integer(difference, &mut checker.flow, span).unwrap();
        let operand = snapshots.expressions[&op.inputs[0]].value.as_ref().unwrap();
        let result = snapshots.expressions[&point].value.as_ref().unwrap();
        assert_eq!(operand.domain, left);
        assert_eq!(result.domain, expected);
        assert_eq!(result.origin, Some(Origin::Expression(binary.owner, point)));
        assert_ne!(result.origin, operand.origin);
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
        assert_eq!(saved.domain, result.domain);
        assert_eq!(saved.origin, result.origin);
        assert_eq!(
            latest.domain,
            Domain::integer(9, &mut checker.flow, span).unwrap()
        );
    }
}

#[test]
pub(crate) fn checked_subtraction_publishes_a_clipped_hull_with_an_interval_on_the_right() {
    let (mut checker, _, _, snapshots) = capture("f:(n<int8>){20-n}");
    let point = *checker.binaries.first_key_value().unwrap().0;
    let span = Span::default();
    let full = Domain::scalar(
        ScalarKind::Int {
            bits: 8,
            signed: true,
        },
        &mut checker.flow,
        span,
    )
    .unwrap()
    .unwrap();
    let Some(Values::Int(values)) = full.values else {
        panic!()
    };
    let expected = Domain {
        values: values
            .constrain(-107, Ordering::Less, false, &mut checker.flow, span)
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
pub(crate) fn checked_subtraction_uses_all_pairs_for_operands_with_a_shared_origin() {
    let (checker, _, _, snapshots) = capture("f:(n<int8>){n-n}");
    let (&point, op) = checker.binaries.first_key_value().unwrap();
    let [left, right] = op
        .inputs
        .map(|id| snapshots.expressions[&id].value.as_ref().unwrap());
    let result = snapshots.expressions[&point].value.as_ref().unwrap();
    assert!(left.origin.is_some());
    assert_eq!(left.origin, right.origin);
    assert_eq!(result.domain, left.domain);
    assert_ne!(result.origin, left.origin);
}

#[test]
pub(crate) fn checked_subtraction_stops_only_the_overflowing_normal_successor() {
    for (source, expected) in [
        ("n<int8>:=-128;n-{n=9;->1};after:n", Domain::BOTTOM),
        (
            "f:(b<boolean>){n<uint64>:=0;|b|n-1;after:b}",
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
