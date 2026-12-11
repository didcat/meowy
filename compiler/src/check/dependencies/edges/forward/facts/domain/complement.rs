use super::negation::integer_domain;
use super::*;

#[test]
pub(crate) fn integer_complement_matches_all_eight_bit_values() {
    let mut flow = Flow::default();
    let span = Span::default();
    for n in u8::MIN..=u8::MAX {
        for (input, expected, signed) in [
            (i128::from(n), i128::from(!n), false),
            (i128::from(n as i8), i128::from(!(n as i8)), true),
        ] {
            let input = Domain::integer(input, &mut flow, span).unwrap();
            let expected = Domain::integer(expected, &mut flow, span).unwrap();
            assert_eq!(
                input
                    .complement_integer(8, signed, &mut flow, span)
                    .unwrap(),
                expected
            );
        }
    }
}

#[test]
pub(crate) fn integer_complement_reverses_exact_sets_and_interval_endpoints() {
    let mut flow = Flow::default();
    let span = Span::default();
    for bits in [8, 16, 32, 64] {
        let half = 1i128 << (bits - 1);
        for (min, max, signed) in [(-half, half - 1, true), (0, 2 * half - 1, false)] {
            for (input, expected) in [
                (Domain::BOTTOM, Domain::BOTTOM),
                (
                    integer_domain(Integers::Set(vec![min, min + 7, max - 3])),
                    integer_domain(Integers::Set(vec![min + 3, max - 7, max])),
                ),
                (
                    integer_domain(Integers::Interval(min + 3, min + 19)),
                    integer_domain(Integers::Interval(max - 19, max - 3)),
                ),
                (
                    integer_domain(Integers::Set((max - 15..=max).collect())),
                    integer_domain(Integers::Set((min..=min + 15).collect())),
                ),
            ] {
                assert_eq!(
                    input
                        .complement_integer(bits, signed, &mut flow, span)
                        .unwrap(),
                    expected,
                    "{bits}, signed={signed}: {input:?}"
                );
            }
        }
    }
}

#[test]
pub(crate) fn integer_complement_rejects_incompatible_domains_and_widths() {
    let mut flow = Flow::default();
    let span = Span::default();
    let mut nullable = integer_domain(Integers::Set(vec![1]));
    nullable.null = true;
    for (input, bits, signed) in [
        (Domain::NULL, 8, false),
        (Domain::boolean(false), 8, true),
        (nullable, 8, false),
        (integer_domain(Integers::Set(vec![-1])), 64, false),
        (integer_domain(Integers::Interval(0, 256)), 8, false),
        (integer_domain(Integers::Set(vec![128])), 8, true),
        (integer_domain(Integers::Set(vec![1, 1])), 16, true),
        (Domain::BOTTOM, 7, false),
        (Domain::BOTTOM, 128, true),
    ] {
        let error = input
            .complement_integer(bits, signed, &mut flow, span)
            .unwrap_err();
        assert!(error.message.contains("identity"), "{bits}: {input:?}");
    }
}

#[test]
pub(crate) fn integer_complement_respects_exact_domain_work_limits() {
    let span = Span::default();
    let max = i128::from(u64::MAX);
    for input in [
        integer_domain(Integers::Set(vec![0, 25, max])),
        integer_domain(Integers::Interval(max - 16, max)),
    ] {
        let mut flow = Flow::default();
        let expected = input
            .complement_integer(64, false, &mut flow, span)
            .unwrap();
        let cost = flow.work;
        for short in [0, 1] {
            flow.work = crate::flow::MAX_PROOF_WORK - cost + short;
            flow.full = false;
            let result = input.complement_integer(64, false, &mut flow, span);
            if short == 0 {
                assert_eq!(result.unwrap(), expected);
            } else {
                assert!(result.unwrap_err().message.contains("budget"));
            }
        }
    }
}
