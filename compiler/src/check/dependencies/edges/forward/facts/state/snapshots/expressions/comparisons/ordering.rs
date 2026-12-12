use super::super::super::{
    capture::tests::{capture, capture_with, capture_without_binary},
    guards::Authority,
};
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

    let (checker, _, _, snapshots) = capture_without_binary("n<int32>:4;n < (2*2)", "*");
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

#[test]
pub(crate) fn integer_ordering_guards_select_writes_on_the_admitted_branches() {
    for (expr, mask) in [("a < a", 1), ("a >= a", 2), ("a < b", 3)] {
        let code = format!("f:(a<int8>,b<int8>){{n<int8>:=0;| {expr} | n=1;n > 0}}");
        let (checker, _, _, snapshots) = capture(&code);
        let guard = snapshots.guards.values().next().unwrap();
        assert_eq!(guard.authority, Authority::Boolean(mask), "{expr}");
        let point = checker
            .binaries
            .iter()
            .find(|(_, op)| op.op == ">")
            .unwrap()
            .0;
        let value = snapshots.expressions[point].value.as_ref().unwrap();
        assert_eq!(value.domain.values, Some(Values::Bool(mask)), "{expr}");
    }
}

#[test]
pub(crate) fn integer_ordering_guards_preserve_dependent_and_missing_control() {
    for (control, expected) in [
        (Some(true), Authority::Dependent),
        (None, Authority::Unknown),
    ] {
        let (checker, _, _, snapshots) = capture_with("f:(n<uint64>){| n <= n | 1}", |obs| {
            assert_eq!(obs.binary_results.len(), 1);
            obs.binary_results.values_mut().next().unwrap().control = control;
        });
        let point = checker.binaries.first_key_value().unwrap().0;
        let value = snapshots.expressions[point].value.as_ref();
        assert_eq!(value.map(|value| value.control), control);
        assert_eq!(
            snapshots.guards.values().next().unwrap().authority,
            expected
        );
    }
}

#[test]
pub(crate) fn integer_ordering_rejects_stale_operand_types_even_for_equal_values() {
    let (mut checker, _, reports, mut snapshots) = capture("n<int8>:1;n >= n");
    let point = *checker.binaries.first_key_value().unwrap().0;
    snapshots.expressions.remove(&point).unwrap();
    let definitions = definitions::Definitions::default();
    let obs = observations::Observations::new(&definitions);
    for index in [0, 1] {
        for kind in [
            ScalarKind::Int {
                bits: 16,
                signed: true,
            },
            ScalarKind::Int {
                bits: 8,
                signed: false,
            },
        ] {
            let mut source = reports.effects[&point].clone();
            let Effect::Binary(op) = &mut source.1 else {
                panic!()
            };
            op.types.inputs[index] = BinaryClass::Scalar(kind);
            let input = observations::BinaryResult {
                point,
                source: &source,
                control: Some(false),
            };
            let error = snapshots
                .binary_expression(point, &input, &obs, &mut checker.flow, Span::default())
                .unwrap_err();
            assert!(error.message.contains("identity"));
            assert!(!snapshots.expressions.contains_key(&point));
        }
    }
}
