use super::*;

#[test]
pub(crate) fn integer_constraints_match_both_edges_and_canonicalize_small_ranges() {
    let mut domains = Vec::new();
    for mask in 1..16 {
        let values: Vec<_> = [-9, -2, 0, 8]
            .into_iter()
            .enumerate()
            .filter_map(|(bit, n)| (mask & (1 << bit) != 0).then_some(n))
            .collect();
        domains.push((Integers::Set(values.clone()), values));
    }
    for high in [8, 9, 12] {
        domains.push((Integers::Interval(-8, high), (-8..=high).collect()));
    }

    for (domain, values) in domains {
        for value in -10..=13 {
            for order in [Ordering::Less, Ordering::Equal, Ordering::Greater] {
                for matches in [true, false] {
                    let kept: Vec<_> = values
                        .iter()
                        .copied()
                        .filter(|n| (n.cmp(&value) == order) == matches)
                        .collect();
                    let interior = matches!(domain, Integers::Interval(low, high)
                        if low < value && value < high && order == Ordering::Equal && !matches);
                    let expected = if interior {
                        Some(domain.clone())
                    } else if kept.len() > LIMIT {
                        Some(Integers::Interval(kept[0], *kept.last().unwrap()))
                    } else if kept.is_empty() {
                        None
                    } else {
                        Some(Integers::Set(kept))
                    };
                    let actual = domain
                        .constrain(value, order, matches, &mut Flow::default(), Span::default())
                        .unwrap();
                    assert_eq!(actual, expected, "{domain:?} {order:?} {value} {matches}");
                }
            }
        }
    }
}

#[test]
pub(crate) fn integer_constraints_bound_work_and_preserve_extreme_endpoints() {
    use Ordering::{Equal, Greater, Less};
    let (min, max) = (i128::MIN, i128::MAX);
    let full = Integers::Interval(min, max);
    let span = Span::default();

    for (domain, value, order, matches, expected) in [
        (&full, min, Less, true, None),
        (&full, max, Greater, true, None),
        (&full, min, Greater, false, Some(Integers::Set(vec![min]))),
        (&full, max, Less, false, Some(Integers::Set(vec![max]))),
        (
            &full,
            min,
            Equal,
            false,
            Some(Integers::Interval(min + 1, max)),
        ),
        (
            &full,
            max,
            Equal,
            false,
            Some(Integers::Interval(min, max - 1)),
        ),
        (&full, 0, Equal, false, Some(full.clone())),
        (
            &full,
            max - 16,
            Greater,
            true,
            Some(Integers::Set((max - 15..=max).collect())),
        ),
        (
            &Integers::Set(vec![min, 0, max]),
            min,
            Greater,
            true,
            Some(Integers::Set(vec![0, max])),
        ),
    ] {
        let mut flow = Flow::default();
        assert_eq!(
            domain
                .constrain(value, order, matches, &mut flow, span)
                .unwrap(),
            expected
        );
        let cost = flow.work;
        assert!(cost <= 4 * (LIMIT + 1) + 4);

        for short in [0, 1] {
            flow.work = crate::flow::MAX_PROOF_WORK - cost + short;
            flow.full = false;
            let result = domain.constrain(value, order, matches, &mut flow, span);
            if short == 0 {
                assert_eq!(result.unwrap(), expected);
            } else {
                assert!(result.unwrap_err().message.contains("budget"));
            }
        }
    }
}

#[test]
pub(crate) fn integer_constraints_reject_malformed_domains_before_intersection() {
    for domain in [
        Integers::Set(vec![]),
        Integers::Set(vec![1, 1]),
        Integers::Set((0..17).collect()),
        Integers::Interval(0, 15),
        Integers::Interval(1, 0),
    ] {
        let error = domain
            .constrain(
                0,
                Ordering::Equal,
                true,
                &mut Flow::default(),
                Span::default(),
            )
            .unwrap_err();
        assert!(error.message.contains("identity"));
    }
}
