use super::super::negation::integer_domain;
use super::*;

#[test]
pub(crate) fn integer_remainder_retains_representable_pairs_at_each_width() {
    let mut flow = Flow::default();
    let span = Span::default();

    for bits in [8, 16, 32, 64] {
        let half = 1i128 << (bits - 1);
        let max = 2 * half - 1;
        for (signed, left, right, expected) in [
            (true, vec![-7, 7], vec![-3, 0, 3], Some(vec![-1, 1])),
            (true, vec![-half], vec![-1, 0], Some(vec![0])),
            (false, vec![7, max], vec![0, 2, max], Some(vec![0, 1, 7])),
            (true, vec![-half, 7], vec![0], None),
            (false, vec![max], vec![0], None),
        ] {
            let kind = ScalarKind::Int { bits, signed };
            let left = integer_domain(Integers::Set(left));
            let right = integer_domain(Integers::Set(right));
            let expected =
                expected.map_or(Domain::BOTTOM, |set| integer_domain(Integers::Set(set)));
            assert_eq!(
                left.checked_integer(&right, "%", kind, &mut flow, span)
                    .unwrap(),
                expected,
                "{bits} bits, signed={signed}"
            );
        }
    }
}

#[test]
pub(crate) fn integer_remainder_uses_the_declared_domain_for_either_interval_operand() {
    let mut flow = Flow::default();
    let span = Span::default();
    let interval = integer_domain(Integers::Interval(1, 17));
    let finite = integer_domain(Integers::Set(vec![3]));

    for signed in [true, false] {
        let kind = ScalarKind::Int { bits: 8, signed };
        let full = Domain::scalar(kind, &mut flow, span).unwrap().unwrap();
        for (left, right) in [(&interval, &finite), (&finite, &interval)] {
            assert_eq!(
                left.checked_integer(right, "%", kind, &mut flow, span)
                    .unwrap(),
                full
            );
        }
    }
}
