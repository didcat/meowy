use super::super::super::capture::tests::capture;
use super::*;

#[test]
pub(crate) fn integer_ordering_correlates_copies_and_keeps_separate_calls_independent() {
    for ty in [
        "int8", "uint8", "int16", "uint16", "int32", "uint32", "int64", "uint64",
    ] {
        let code = format!(
            "get<{ty}>:(){{->1}};a:get();b:a;a < b;a <= b;a > b;a >= b;
                           a < get();a <= get();a > get();a >= get()"
        );
        let (checker, _, _, snapshots) = capture(&code);
        let mut ops: Vec<_> = checker.binaries.iter().collect();
        ops.sort_by_key(|(_, op)| op.span.start);
        assert_eq!(ops.len(), 8);
        for ((&point, op), mask) in ops.into_iter().zip([1, 2, 1, 2, 3, 3, 3, 3]) {
            let value = snapshots.expressions[&point].value.as_ref().unwrap();
            assert_eq!(
                value.domain.values,
                Some(Values::Bool(mask)),
                "{ty} {}",
                op.op
            );
            assert!(!value.domain.null && !value.control);
            assert_eq!(value.origin, Some(Origin::Expression(op.owner, point)));
            assert_eq!((value.local, value.version), (None, None));
        }
    }
}

#[test]
pub(crate) fn integer_ordering_uses_each_read_at_its_own_completion() {
    let code = "n<int8>:=1;n < {n=2;->n};n <= 1;n > {n=-3;->n};n >= -3";
    let (checker, _, _, snapshots) = capture(code);
    let mut ops: Vec<_> = checker.binaries.iter().collect();
    ops.sort_by_key(|(_, op)| op.span.start);
    assert_eq!(ops.len(), 4);
    for ((&point, _), expected) in ops.into_iter().zip([true, false, true, true]) {
        let value = snapshots.expressions[&point].value.as_ref().unwrap();
        assert_eq!(value.domain, Domain::boolean(expected));
    }
}

#[test]
pub(crate) fn integer_ordering_distinguishes_stops_unreachable_inputs_and_missing_facts() {
    for expr in ["stop() < n", "n >= stop()"] {
        let code = format!("stop<never>:(){{@\"debug\".panic(\"stop\")}};n<uint64>:7;{expr}");
        let (checker, _, _, snapshots) = capture(&code);
        let point = *checker.binaries.first_key_value().unwrap().0;
        assert!(!snapshots.rows.contains_key(&Port::Normal(point)));
        assert!(!snapshots.expressions.contains_key(&point));
    }
    let (checker, _, _, snapshots) = capture("f:(stop<never>,n<int32>){n >= n}");
    let point = checker.binaries.first_key_value().unwrap().0;
    let value = snapshots.expressions[point].value.as_ref().unwrap();
    assert_eq!(value.domain, Domain::BOTTOM);
    assert_eq!(value.origin, None);

    let (checker, _, _, snapshots) = capture("n<int32>:4;n < (2+2)");
    let point = checker
        .binaries
        .iter()
        .find(|(_, op)| op.op == "<")
        .unwrap()
        .0;
    assert!(snapshots.expressions[point].value.is_none());
}

#[test]
pub(crate) fn floating_string_and_projected_ordering_stay_outside_integer_capture() {
    for code in [
        "a<float32>:1.5;a <= a",
        "s:\"a\";s > s",
        "r:{->1;->tag:2};r < 3",
    ] {
        let (checker, _, _, snapshots) = capture(code);
        let point = *checker.binaries.first_key_value().unwrap().0;
        assert!(snapshots.rows.contains_key(&Port::Normal(point)));
        assert!(!snapshots.expressions.contains_key(&point), "{code}");
    }
}
