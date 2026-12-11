use super::*;

pub(super) fn integer_domain(values: Integers) -> Domain {
    Domain {
        values: Some(Values::Int(values)),
        null: false,
    }
}

#[test]
pub(crate) fn signed_negation_matches_int8_singleton_results() {
    let mut flow = Flow::default();
    let span = Span::default();
    for value in i8::MIN..=i8::MAX {
        let input = Domain::integer(i128::from(value), &mut flow, span).unwrap();
        let expected = match value.checked_neg() {
            Some(value) => Domain::integer(i128::from(value), &mut flow, span).unwrap(),
            None => Domain::BOTTOM,
        };
        assert_eq!(input.negate_signed(8, &mut flow, span).unwrap(), expected);
    }
}

#[test]
pub(crate) fn signed_negation_preserves_exact_sets_and_normalizes_intervals() {
    let mut flow = Flow::default();
    let span = Span::default();
    for bits in [8, 16, 32, 64] {
        let max = (1i128 << (bits - 1)) - 1;
        let min = -max - 1;
        for (input, expected) in [
            (Domain::BOTTOM, Domain::BOTTOM),
            (integer_domain(Integers::Set(vec![min])), Domain::BOTTOM),
            (
                integer_domain(Integers::Set(vec![min, min + 2, -3, 0, 5, max])),
                integer_domain(Integers::Set(vec![-max, -5, 0, 3, max - 1])),
            ),
            (
                integer_domain(Integers::Interval(min, max)),
                integer_domain(Integers::Interval(-max, max)),
            ),
            (
                integer_domain(Integers::Interval(min, min + 16)),
                integer_domain(Integers::Set((max - 15..=max).collect())),
            ),
        ] {
            assert_eq!(
                input.negate_signed(bits, &mut flow, span).unwrap(),
                expected,
                "{bits}: {input:?}"
            );
        }
    }
}

#[test]
pub(crate) fn signed_negation_rejects_incompatible_domains_and_widths() {
    let mut flow = Flow::default();
    let span = Span::default();
    let mut nullable = integer_domain(Integers::Set(vec![1]));
    nullable.null = true;
    for (input, bits) in [
        (Domain::NULL, 8),
        (Domain::boolean(false), 8),
        (nullable, 8),
        (integer_domain(Integers::Set(vec![-129])), 8),
        (integer_domain(Integers::Interval(0, 128)), 8),
        (integer_domain(Integers::Set(vec![i128::MIN])), 64),
        (integer_domain(Integers::Set(vec![1, 1])), 8),
        (Domain::BOTTOM, 0),
        (Domain::BOTTOM, 128),
    ] {
        let error = input.negate_signed(bits, &mut flow, span).unwrap_err();
        assert!(error.message.contains("identity"), "{bits}: {input:?}");
    }
}

#[test]
pub(crate) fn signed_negation_respects_exact_work_limits() {
    let span = Span::default();
    for input in [
        integer_domain(Integers::Set(vec![-128, -33, 0, 20])),
        integer_domain(Integers::Interval(-128, -112)),
    ] {
        let mut flow = Flow::default();
        let expected = input.negate_signed(8, &mut flow, span).unwrap();
        let cost = flow.work;
        for short in [0, 1] {
            flow.work = crate::flow::MAX_PROOF_WORK - cost + short;
            flow.full = false;
            let result = input.negate_signed(8, &mut flow, span);
            if short == 0 {
                assert_eq!(result.unwrap(), expected);
            } else {
                assert!(result.unwrap_err().message.contains("budget"));
            }
        }
    }
}
