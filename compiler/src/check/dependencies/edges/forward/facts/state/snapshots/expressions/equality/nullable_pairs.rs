use super::*;

#[test]
pub(crate) fn nullable_integer_comparisons_match_all_admitted_pairs_and_shared_origins() {
    let span = Span::default();
    let ty = BinaryClass::NullableInt {
        bits: 8,
        signed: true,
    };
    let tags = [None, Some(-128), Some(0), Some(127)];
    let mut domains = Vec::new();
    for mask in 0..16 {
        let mut flow = Flow::new();
        let mut domain = Domain::BOTTOM;
        let mut admitted = Vec::new();
        for (i, tag) in tags.into_iter().enumerate() {
            if mask & (1 << i) != 0 {
                let value = match tag {
                    None => Domain::NULL,
                    Some(n) => Domain::integer(n, &mut flow, span).unwrap(),
                };
                domain = domain.join(&value, &mut flow, span).unwrap();
                admitted.push(tag);
            }
        }
        domains.push((domain, admitted));
    }
    for (left, a) in &domains {
        for (right, b) in &domains {
            for same in [true, false] {
                let value = |domain: &Domain| Scalar {
                    domain: domain.clone(),
                    origin: same.then_some(Origin::Expression(0, 1)),
                    control: false,
                    local: None,
                    version: None,
                };
                for negate in [true, false] {
                    let mut mask = 0;
                    for x in a {
                        for y in b {
                            if !same || x == y {
                                mask |= 1 << u8::from((x == y) != negate);
                            }
                        }
                    }
                    let result = compare(
                        &value(left),
                        &value(right),
                        ty,
                        if negate { "!=" } else { "==" },
                        &mut Flow::new(),
                        span,
                    )
                    .unwrap();
                    assert_eq!(
                        result.values,
                        (mask != 0).then_some(Values::Bool(mask)),
                        "{a:?} {b:?} {same} {negate}"
                    );
                    assert!(!result.null);
                }
            }
        }
    }
}

#[test]
pub(crate) fn nullable_integer_comparisons_check_even_the_operand_opposite_known_null() {
    let span = Span::default();
    let mut flow = Flow::new();
    let ty = BinaryClass::NullableInt {
        bits: 8,
        signed: false,
    };
    let null = Scalar {
        domain: Domain::NULL,
        origin: None,
        control: false,
        local: None,
        version: None,
    };
    let large = Domain::integer(256, &mut flow, span).unwrap();
    for domain in [
        Domain::integer(-1, &mut flow, span).unwrap(),
        large.join(&Domain::NULL, &mut flow, span).unwrap(),
        Domain::boolean(false),
    ] {
        let bad = Scalar {
            domain,
            ..null.clone()
        };
        for (a, b) in [(&null, &bad), (&bad, &null)] {
            assert!(
                compare(a, b, ty, "==", &mut flow, span)
                    .unwrap_err()
                    .message
                    .contains("identity")
            );
        }
    }
}
