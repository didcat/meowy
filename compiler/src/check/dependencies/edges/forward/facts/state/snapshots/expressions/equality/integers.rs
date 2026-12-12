use super::super::super::capture::tests::{capture, capture_without_binary};
use super::*;

#[test]
pub(crate) fn integer_equality_keeps_copies_correlated_and_calls_independent_at_every_width() {
    for ty in [
        "int8", "uint8", "int16", "uint16", "int32", "uint32", "int64", "uint64",
    ] {
        let code = format!("get<{ty}>:(){{->1}};a:get();copy:a;a==copy;a!=copy;a==get();a!=get()");
        let (checker, _, _, snapshots) = capture(&code);
        let mut ops: Vec<_> = checker.binaries.iter().collect();
        ops.sort_by_key(|(_, op)| op.span.start);
        assert_eq!(ops.len(), 4);
        for ((&point, op), mask) in ops.into_iter().zip([2, 1, 3, 3]) {
            let value = snapshots.expressions[&point].value.as_ref().unwrap();
            assert_eq!(value.domain.values, Some(Values::Bool(mask)), "{ty}");
            assert!(!value.domain.null && !value.control);
            assert_eq!(value.origin, Some(Origin::Expression(op.owner, point)));
            assert_eq!((value.local, value.version), (None, None));
        }
    }
}

#[test]
pub(crate) fn integer_equality_preserves_sparse_joins_and_reads_before_writes() {
    let code = "f:(flag<boolean>){n<int8>:=1;|flag|n=3;n==2;n!=3;n=={n=2;->n};n==2}";
    let (checker, _, _, snapshots) = capture(code);
    let mut ops: Vec<_> = checker.binaries.iter().collect();
    ops.sort_by_key(|(_, op)| op.span.start);
    assert_eq!(ops.len(), 4);
    for ((point, _), mask) in ops.into_iter().zip([1, 3, 1, 2]) {
        let value = snapshots.expressions[point].value.as_ref().unwrap();
        assert_eq!(value.domain.values, Some(Values::Bool(mask)));
    }
}

#[test]
pub(crate) fn integer_equality_distinguishes_stopped_unreachable_and_missing_operands() {
    let (checker, _, _, snapshots) =
        capture("stop<never>:(){@\"debug\".panic(\"stop\")};n<uint64>:7;n==stop()");
    let point = *checker.binaries.first_key_value().unwrap().0;
    assert!(!snapshots.rows.contains_key(&Port::Normal(point)));
    assert!(!snapshots.expressions.contains_key(&point));

    let (checker, _, _, snapshots) = capture("f:(stop<never>,n<int32>){n!=n}");
    let point = checker.binaries.first_key_value().unwrap().0;
    let value = snapshots.expressions[point].value.as_ref().unwrap();
    assert_eq!(value.domain, Domain::BOTTOM);
    assert_eq!(value.origin, None);

    let (checker, _, _, snapshots) = capture_without_binary("7==(1*7)", "*");
    let point = checker
        .binaries
        .iter()
        .find(|(_, op)| op.op == "==")
        .unwrap()
        .0;
    assert!(snapshots.expressions[point].value.is_none());
}

#[test]
pub(crate) fn integer_comparisons_publish_only_with_exact_work_and_storage() {
    for (code, mask) in [
        ("f:(n<int64>){n==n}", 2),
        ("f:(n<int64>){n < n}", 1),
        ("f:(a<uint64>,b<uint64>){a >= b}", 3),
    ] {
        let (mut checker, _, reports, mut snapshots) = capture(code);
        let point = *checker.binaries.first_key_value().unwrap().0;
        let input = observations::BinaryResult {
            point,
            source: &reports.effects[&point],
            control: Some(false),
        };
        let definitions = definitions::Definitions::default();
        let obs = observations::Observations::new(&definitions);
        let span = Span::default();
        let expected = snapshots.expressions.remove(&point).unwrap();
        assert_eq!(
            expected.value.as_ref().unwrap().domain.values,
            Some(Values::Bool(mask))
        );
        let start = checker.flow.work;
        snapshots
            .binary_expression(point, &input, &obs, &mut checker.flow, span)
            .unwrap();
        let cost = checker.flow.work - start;
        assert_eq!(snapshots.expressions.remove(&point).unwrap(), expected);
        let weight = expected.weight();
        for (room, short, pass) in [
            (weight - 1, 0, false),
            (weight, 1, false),
            (weight, 0, true),
        ] {
            snapshots.parts = room;
            checker.flow.work = crate::flow::MAX_PROOF_WORK - cost + short;
            checker.flow.full = false;
            let result = snapshots.binary_expression(point, &input, &obs, &mut checker.flow, span);
            if pass {
                assert_eq!(result.unwrap(), Some(false));
                assert_eq!(snapshots.parts, 0);
                assert_eq!(snapshots.expressions[&point], expected);
            } else {
                assert!(result.unwrap_err().message.contains("budget"));
                assert_eq!(snapshots.parts, room);
                assert!(!snapshots.expressions.contains_key(&point));
            }
        }
    }
}
