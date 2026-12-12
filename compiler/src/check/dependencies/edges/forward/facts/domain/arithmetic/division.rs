use super::super::negation::integer_domain;
use super::*;

#[test]
pub(crate) fn integer_division_keeps_representable_truncated_pairs_at_each_width() {
    let mut flow = Flow::default();
    let span = Span::default();

    for bits in [8, 16, 32, 64] {
        let half = 1i128 << (bits - 1);
        let max = 2 * half - 1;
        for (signed, left, right, expected) in [
            (
                true,
                vec![-half, -7, 7, half - 1],
                vec![-1, 0, 2],
                vec![1 - half, -half / 2, -7, -3, 3, 7, (half - 1) / 2],
            ),
            (false, vec![7, max], vec![0, 2, max], vec![0, 1, 3, max / 2]),
        ] {
            let kind = ScalarKind::Int { bits, signed };
            let left = integer_domain(Integers::Set(left));
            let right = integer_domain(Integers::Set(right));
            assert_eq!(
                left.checked_integer(&right, "/", kind, &mut flow, span)
                    .unwrap(),
                integer_domain(Integers::Set(expected)),
                "{bits} bits, signed={signed}"
            );
        }
    }
}

#[test]
pub(crate) fn integer_division_returns_bottom_for_invalid_finite_pairs() {
    let mut flow = Flow::default();
    let span = Span::default();

    for (signed, left, right) in [
        (true, i128::from(i64::MIN), vec![-1, 0]),
        (false, i128::from(u64::MAX), vec![0]),
    ] {
        let kind = ScalarKind::Int { bits: 64, signed };
        let left = integer_domain(Integers::Set(vec![left]));
        let right = integer_domain(Integers::Set(right));
        assert_eq!(
            left.checked_integer(&right, "/", kind, &mut flow, span)
                .unwrap(),
            Domain::BOTTOM
        );
    }
}

#[test]
pub(crate) fn integer_division_uses_the_declared_domain_for_either_interval_operand() {
    let mut flow = Flow::default();
    let span = Span::default();
    let interval = integer_domain(Integers::Interval(1, 17));
    let set = integer_domain(Integers::Set(vec![2, 3]));

    for signed in [true, false] {
        let kind = ScalarKind::Int { bits: 8, signed };
        let full = Domain::scalar(kind, &mut flow, span).unwrap().unwrap();
        for (left, right, expected) in [
            (&interval, &set, &full),
            (&set, &interval, &full),
            (&interval, &interval, &full),
            (&Domain::BOTTOM, &interval, &Domain::BOTTOM),
            (&interval, &Domain::BOTTOM, &Domain::BOTTOM),
        ] {
            assert_eq!(
                &left
                    .checked_integer(right, "/", kind, &mut flow, span)
                    .unwrap(),
                expected
            );
        }
    }
}
