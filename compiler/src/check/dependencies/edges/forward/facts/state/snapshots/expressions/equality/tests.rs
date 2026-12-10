use super::super::super::capture::tests::capture;
use super::*;

#[test]
pub(crate) fn integer_comparison_checks_the_declared_width_and_signedness_on_both_sides() {
    let span = Span::default();
    let mut flow = Flow::new();
    let mut scalar = |n| Scalar {
        domain: Domain::integer(n, &mut flow, span).unwrap(),
        local: None,
        version: None,
        origin: None,
        control: false,
    };
    let byte = scalar(255);
    let negative = scalar(-1);
    let too_large = scalar(256);
    let bottom = Scalar {
        domain: Domain::BOTTOM,
        ..byte.clone()
    };
    let unsigned = BinaryClass::Scalar(ScalarKind::Int {
        bits: 8,
        signed: false,
    });
    let signed = BinaryClass::Scalar(ScalarKind::Int {
        bits: 8,
        signed: true,
    });
    assert_eq!(
        compare(&byte, &byte, unsigned, "==", &mut flow, span).unwrap(),
        Domain::boolean(true)
    );
    assert_eq!(
        compare(&negative, &negative, signed, "!=", &mut flow, span).unwrap(),
        Domain::boolean(false)
    );
    assert_eq!(
        compare(&bottom, &byte, unsigned, "==", &mut flow, span).unwrap(),
        Domain::BOTTOM
    );
    for (bad, ty) in [
        (&negative, unsigned),
        (&byte, signed),
        (&too_large, unsigned),
    ] {
        for (left, right) in [(bad, &bottom), (&bottom, bad)] {
            assert!(
                compare(left, right, ty, "==", &mut flow, span)
                    .unwrap_err()
                    .message
                    .contains("identity")
            );
        }
    }
    for domain in [Domain::NULL, Domain::boolean(false)] {
        let bad = Scalar {
            domain,
            ..byte.clone()
        };
        assert!(compare(&bad, &byte, unsigned, "==", &mut flow, span).is_err());
    }
}

#[test]
pub(crate) fn boolean_comparisons_distinguish_copies_from_independent_calls() {
    for ty in ["boolean", "boolean><null"] {
        let code =
            format!("get<{ty}>:(){{->false}};a:get();copy:a;a==copy;a!=copy;a==get();a!=get()");
        let (checker, _, _, snapshots) = capture(&code);
        let mut ops: Vec<_> = checker.binaries.iter().collect();
        ops.sort_by_key(|(_, op)| op.span.start);
        assert_eq!(ops.len(), 4);
        for ((&point, op), expected) in ops.into_iter().zip([2, 1, 3, 3]) {
            let value = snapshots.expressions[&point].value.as_ref().unwrap();
            assert_eq!(value.domain.values, Some(Values::Bool(expected)), "{code}");
            assert!(!value.domain.null && !value.control);
            assert_eq!(value.origin, Some(Origin::Expression(op.owner, point)));
            assert_eq!((value.local, value.version), (None, None));
        }
    }
}

#[test]
pub(crate) fn boolean_comparisons_use_the_left_read_saved_before_a_right_operand_write() {
    let code = "n<boolean><null>:=null;n=={n=true;->n};n==n";
    let (checker, _, _, snapshots) = capture(code);
    assert_eq!(checker.binaries.len(), 2);
    for (&point, op) in &checker.binaries {
        let [left, right] = op
            .inputs
            .map(|input| snapshots.expressions[&input].value.as_ref().unwrap());
        let same = left.origin == right.origin;
        assert_eq!(same, op.span.start == code.rfind("n==n").unwrap());
        assert_eq!(left.domain.null, !same);
        assert_eq!(right.domain, Domain::boolean(true));
        assert_eq!(
            snapshots.expressions[&point].value.as_ref().unwrap().domain,
            Domain::boolean(same)
        );
    }
}

#[test]
pub(crate) fn boolean_comparisons_match_enumerated_pairs_for_all_nullable_domains() {
    let value = |mask: u8, origin| Scalar {
        domain: Domain {
            values: (mask & 3 != 0).then_some(Values::Bool(mask & 3)),
            null: mask & 4 != 0,
        },
        local: None,
        version: None,
        origin,
        control: false,
    };
    for a in 0..8 {
        for b in 0..8 {
            for same in [false, true] {
                let origin = same.then_some(Origin::Expression(0, 1));
                for negate in [false, true] {
                    let mut expected = 0;
                    for x in 0..3 {
                        for y in 0..3 {
                            if a & (1 << x) != 0 && b & (1 << y) != 0 && (!same || x == y) {
                                expected |= 1 << u8::from((x == y) != negate);
                            }
                        }
                    }
                    let result = compare(
                        &value(a, origin),
                        &value(b, origin),
                        BinaryClass::NullableBool,
                        if negate { "!=" } else { "==" },
                        &mut Flow::new(),
                        Span::default(),
                    )
                    .unwrap();
                    assert_eq!(
                        result,
                        value(expected, None).domain,
                        "{a} {b} {same} {negate}"
                    );
                }
            }
        }
    }
}
