use super::*;

pub(super) fn scalar(domain: Domain, origin: Option<Origin>) -> Scalar {
    Scalar {
        domain,
        origin,
        local: None,
        version: None,
        control: false,
    }
}

#[test]
pub(crate) fn ordered_integer_predicates_include_equal_endpoints_only_when_requested() {
    let ty = BinaryClass::Scalar(ScalarKind::Int {
        bits: 8,
        signed: true,
    });
    let mut flow = Flow::new();
    let span = Span::default();
    for (x, y) in [(-128, 127), (127, 127), (127, -128)] {
        for same in [false, true] {
            let origin = same.then_some(Origin::Expression(0, 1));
            let left = scalar(Domain::integer(x, &mut flow, span).unwrap(), origin);
            let right = scalar(Domain::integer(y, &mut flow, span).unwrap(), origin);
            for (op, value) in [("<", x < y), ("<=", x <= y), (">", x > y), (">=", x >= y)] {
                let expected = if same && x != y {
                    Domain::BOTTOM
                } else {
                    Domain::boolean(value)
                };
                assert_eq!(
                    compare(&left, &right, ty, op, &mut flow, span).unwrap(),
                    expected
                );
            }
        }
    }
}

#[test]
pub(crate) fn ordering_checks_both_declared_integer_domains_even_at_bottom() {
    let mut flow = Flow::new();
    let span = Span::default();
    let byte = BinaryClass::Scalar(ScalarKind::Int {
        bits: 8,
        signed: false,
    });
    let bottom = scalar(Domain::BOTTOM, None);
    for domain in [
        Domain::integer(-1, &mut flow, span).unwrap(),
        Domain::integer(256, &mut flow, span).unwrap(),
        Domain::boolean(false),
        Domain::NULL,
    ] {
        let bad = scalar(domain, None);
        for (left, right) in [(&bad, &bottom), (&bottom, &bad)] {
            let error = compare(left, right, byte, "<=", &mut flow, span).unwrap_err();
            assert!(error.message.contains("identity"));
        }
    }
    for ty in [
        BinaryClass::Scalar(ScalarKind::Int {
            bits: 24,
            signed: true,
        }),
        BinaryClass::NullableInt {
            bits: 8,
            signed: false,
        },
        BinaryClass::Scalar(ScalarKind::Bool),
        BinaryClass::NullableBool,
        BinaryClass::Scalar(ScalarKind::Float { bits: 32 }),
        BinaryClass::Scalar(ScalarKind::String),
    ] {
        assert!(compare(&bottom, &bottom, ty, ">", &mut flow, span).is_err());
    }
    assert_eq!(
        compare(&bottom, &bottom, byte, ">=", &mut flow, span).unwrap(),
        Domain::BOTTOM
    );
}
