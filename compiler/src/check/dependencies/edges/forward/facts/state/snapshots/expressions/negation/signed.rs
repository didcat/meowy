use super::super::super::capture::tests::capture;
use super::*;
use std::cmp::Ordering;

mod boundaries;
mod projected;

#[test]
pub(crate) fn signed_negation_snapshots_map_the_full_declared_range() {
    for bits in [8, 16, 32, 64] {
        let (mut checker, _, _, snapshots) = capture(&format!("f:(n<int{bits}>){{-n}}"));
        let (&point, op) = checker.unaries.first_key_value().unwrap();
        let span = Span::default();
        let full = Domain::scalar(
            ScalarKind::Int { bits, signed: true },
            &mut checker.flow,
            span,
        )
        .unwrap()
        .unwrap();
        let Some(Values::Int(values)) = &full.values else {
            panic!()
        };
        let min = -(1i128 << (bits - 1));
        let expected = Domain {
            values: values
                .constrain(min, Ordering::Equal, false, &mut checker.flow, span)
                .unwrap()
                .map(Values::Int),
            null: false,
        };
        let operand = snapshots.expressions[&op.input].value.as_ref().unwrap();
        let result = snapshots.expressions[&point].value.as_ref().unwrap();
        assert_eq!(operand.domain, full);
        assert_eq!(result.domain, expected);
        assert_eq!(result.origin, Some(Origin::Expression(op.owner, point)));
        assert_eq!((result.local, result.version), (None, None));
        assert_eq!(
            snapshots.after(Port::Normal(point)),
            snapshots.after(Port::Operation(point))
        );
    }
}

#[test]
pub(crate) fn signed_negation_snapshots_keep_successful_set_values_across_source_writes() {
    let source = "f:(b<boolean>){n<int8>:=-128;|b|n=5;saved:-n;n=9;n;saved}";
    let (mut checker, _, _, snapshots) = capture(source);
    let (&point, op) = checker.unaries.last_key_value().unwrap();
    let mut integer = |n| Domain::integer(n, &mut checker.flow, Span::default()).unwrap();
    let min = integer(-128);
    let five = integer(5);
    let mapped = integer(-5);
    let latest = integer(9);
    let saved = min.join(&five, &mut checker.flow, Span::default()).unwrap();

    let input = snapshots.expressions[&op.input].value.as_ref().unwrap();
    let result = snapshots.expressions[&point].value.as_ref().unwrap();
    assert_eq!(input.domain, saved);
    assert_eq!(result.domain, mapped);
    assert_ne!(result.origin, input.origin);
    let mut reads = checker.local_reads.keys().rev();
    let copy = snapshots.expressions[reads.next().unwrap()]
        .value
        .as_ref()
        .unwrap();
    let current = snapshots.expressions[reads.next().unwrap()]
        .value
        .as_ref()
        .unwrap();
    assert_eq!(copy.domain, mapped);
    assert_eq!(copy.origin, result.origin);
    assert_eq!(current.domain, latest);
    assert_eq!(
        snapshots.after(Port::Normal(point)),
        snapshots.after(Port::Operation(point))
    );
}

#[test]
pub(crate) fn signed_negation_snapshots_stop_the_overflowing_path_at_checked_completion() {
    for (source, expected) in [
        ("n<int8>:=-128;-n;after:n", Domain::BOTTOM),
        (
            "f:(b<boolean>){n<int8>:=-128;|b|-n;after:b}",
            Domain::boolean(false),
        ),
    ] {
        let (checker, _, _, snapshots) = capture(source);
        let point = *checker.unaries.last_key_value().unwrap().0;
        let result = snapshots.expressions[&point].value.as_ref().unwrap();
        assert_eq!(result.domain, Domain::BOTTOM);
        assert_eq!(result.origin, None);
        let operation = snapshots.after(Port::Operation(point));
        let normal = snapshots.after(Port::Normal(point));
        assert!(matches!(operation, Some(View::Known(state)) if state.reach != FALSE));
        assert!(matches!(normal, Some(View::Known(state)) if state.reach == FALSE));
        assert_eq!(snapshots.before(Port::Normal(point)), normal);
        let read = checker.local_reads.last_key_value().unwrap().0;
        assert_eq!(
            snapshots.expressions[read].value.as_ref().unwrap().domain,
            expected
        );
    }
}
