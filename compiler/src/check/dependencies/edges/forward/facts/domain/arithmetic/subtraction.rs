use super::super::negation::integer_domain;
use super::*;

#[test]
pub(crate) fn integer_subtraction_keeps_ordered_representable_pairs_at_each_width() {
    let mut flow = Flow::default();
    let span = Span::default();
    for bits in [8, 16, 32, 64] {
        let half = 1i128 << (bits - 1);
        let max = 2 * half - 1;
        for (signed, left, right, forward, reverse) in [
            (
                true,
                [-half, half - 1],
                [-half, 1],
                vec![0, half - 2],
                vec![2 - half, 0],
            ),
            (false, [0, max], [1, max], vec![0, max - 1], vec![0, 1, max]),
        ] {
            let kind = ScalarKind::Int { bits, signed };
            let left = integer_domain(Integers::Set(left.to_vec()));
            let right = integer_domain(Integers::Set(right.to_vec()));
            for (left, right, expected) in [(&left, &right, forward), (&right, &left, reverse)] {
                assert_eq!(
                    left.checked_integer(right, "-", kind, &mut flow, span)
                        .unwrap(),
                    integer_domain(Integers::Set(expected)),
                    "{bits} bits, signed={signed}"
                );
            }
        }
    }
}

#[test]
pub(crate) fn integer_subtraction_canonicalizes_clipped_difference_hulls() {
    let mut flow = Flow::default();
    let span = Span::default();
    for (signed, left, right, expected) in [
        (
            false,
            Integers::Set((32..48).collect()),
            Integers::Set(vec![0, 32]),
            Some(Integers::Interval(0, 47)),
        ),
        (
            false,
            Integers::Set(vec![6]),
            Integers::Interval(0, 31),
            Some(Integers::Set((0..=6).collect())),
        ),
        (
            false,
            Integers::Interval(0, 31),
            Integers::Set(vec![6]),
            Some(Integers::Interval(0, 25)),
        ),
        (
            false,
            Integers::Set(vec![6]),
            Integers::Interval(7, 31),
            None,
        ),
        (
            true,
            Integers::Interval(111, 127),
            Integers::Interval(-32, -16),
            Some(Integers::Set(vec![127])),
        ),
        (
            true,
            Integers::Interval(-32, -16),
            Integers::Interval(111, 127),
            Some(Integers::Set(vec![-128, -127])),
        ),
    ] {
        let kind = ScalarKind::Int { bits: 8, signed };
        let left = integer_domain(left);
        let right = integer_domain(right);
        assert_eq!(
            left.checked_integer(&right, "-", kind, &mut flow, span)
                .unwrap(),
            expected.map_or(Domain::BOTTOM, integer_domain)
        );
    }
}
