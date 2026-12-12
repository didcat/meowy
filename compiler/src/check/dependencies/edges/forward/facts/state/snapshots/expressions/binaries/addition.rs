use super::super::super::capture::tests::capture;
use super::*;
use crate::check::dependencies::ScalarKind;
use domain::Values;
use std::cmp::Ordering;

mod boundaries;
mod projected;

#[test]
pub(crate) fn checked_addition_keeps_saved_left_values_and_successful_pairs() {
    for (ty, low, high) in [
        ("int8", 126, 127),
        ("uint64", i128::from(u64::MAX) - 1, i128::from(u64::MAX)),
    ] {
        let source =
            format!("f:(b<boolean>){{n<{ty}>:={low};|b|n={high};saved:n+{{n=9;->1}};n;saved}}");
        let (mut checker, _, reports, snapshots) = capture(&source);
        let (&point, binary) = checker.binaries.first_key_value().unwrap();
        let (_, Effect::Binary(op)) = &reports.effects[&point] else {
            panic!()
        };
        assert!(op.plan.checked && op.checked_integer().is_some());
        assert_eq!(op.plan.primary, [false; 2]);
        let span = Span::default();
        let low = Domain::integer(low, &mut checker.flow, span).unwrap();
        let high = Domain::integer(high, &mut checker.flow, span).unwrap();
        let left = low.join(&high, &mut checker.flow, span).unwrap();

        let operand = snapshots.expressions[&op.inputs[0]].value.as_ref().unwrap();
        let result = snapshots.expressions[&point].value.as_ref().unwrap();
        assert_eq!(operand.domain, left);
        assert_eq!(result.domain, high);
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
pub(crate) fn checked_addition_publishes_a_clipped_interval_from_parameter_facts() {
    let (mut checker, _, _, snapshots) = capture("f:(n<int8>){n+20}");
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
pub(crate) fn checked_addition_stops_only_the_overflowing_normal_successor() {
    for (source, expected) in [
        ("n<int8>:=127;n+{n=9;->1};after:n", Domain::BOTTOM),
        (
            "f:(b<boolean>){n<uint64>:=18446744073709551615;|b|n+1;after:b}",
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
