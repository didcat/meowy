use super::super::super::capture::tests::capture;
use super::*;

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
                        true,
                        negate,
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
