use super::super::negation::integer_domain;
use super::*;

#[test]
pub(crate) fn integer_multiplication_keeps_representable_pairs_at_each_width() {
    let mut flow = Flow::default();
    let span = Span::default();

    for bits in [8, 16, 32, 64] {
        let half = 1i128 << (bits - 1);
        let max = 2 * half - 1;
        for (signed, left, right, expected) in [
            (
                true,
                vec![-half, -1, 0, half - 1],
                vec![-1, 1, 2],
                vec![-half, 1 - half, -2, -1, 0, 1, half - 1],
            ),
            (false, vec![0, max], vec![0, 1, max], vec![0, max]),
        ] {
            let kind = ScalarKind::Int { bits, signed };
            let left = integer_domain(Integers::Set(left));
            let right = integer_domain(Integers::Set(right));
            assert_eq!(
                left.checked_integer(&right, "*", kind, &mut flow, span)
                    .unwrap(),
                integer_domain(Integers::Set(expected)),
                "{bits} bits, signed={signed}"
            );
        }
    }
}

#[test]
pub(crate) fn integer_multiplication_canonicalizes_clipped_product_hulls() {
    let mut flow = Flow::default();
    let span = Span::default();

    for (signed, left, right, expected) in [
        (
            true,
            Integers::Interval(-24, -8),
            Integers::Interval(-30, -14),
            Some(Integers::Set((112..=127).collect())),
        ),
        (
            true,
            Integers::Interval(-3, 13),
            Integers::Interval(-30, -14),
            Some(Integers::Interval(-128, 90)),
        ),
        (
            true,
            Integers::Interval(-128, -112),
            Integers::Set(vec![2]),
            None,
        ),
        (
            false,
            Integers::Set((0..16).collect()),
            Integers::Set(vec![0, 1, 16]),
            Some(Integers::Interval(0, 240)),
        ),
    ] {
        let kind = ScalarKind::Int { bits: 8, signed };
        let left = integer_domain(left);
        let right = integer_domain(right);
        let expected = expected.map_or(Domain::BOTTOM, integer_domain);
        for (left, right) in [(&left, &right), (&right, &left)] {
            assert_eq!(
                left.checked_integer(right, "*", kind, &mut flow, span)
                    .unwrap(),
                expected
            );
        }
    }
}

#[test]
pub(crate) fn integer_multiplication_clips_uint64_products_above_i128_max() {
    let mut flow = Flow::default();
    let span = Span::default();
    let kind = ScalarKind::Int {
        bits: 64,
        signed: false,
    };
    let max = i128::from(u64::MAX);
    let zero = integer_domain(Integers::Set(vec![0]));
    let interval = integer_domain(Integers::Interval(2, max));
    let high = integer_domain(Integers::Interval(max - 16, max));
    let top = integer_domain(Integers::Set(vec![max]));

    for (left, right, expected) in [
        (
            &interval,
            &interval,
            integer_domain(Integers::Interval(4, max)),
        ),
        (&zero, &interval, zero.clone()),
        (&high, &high, Domain::BOTTOM),
        (&top, &top, Domain::BOTTOM),
    ] {
        assert_eq!(
            left.checked_integer(right, "*", kind, &mut flow, span)
                .unwrap(),
            expected
        );
    }
}
