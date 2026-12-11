use super::super::super::capture::tests::capture;
use super::*;

#[test]
pub(crate) fn nullable_integer_equality_preserves_copy_identity_at_every_width() {
    for ty in [
        "int8", "uint8", "int16", "uint16", "int32", "uint32", "int64", "uint64",
    ] {
        let code = format!("get<{ty}><null>:(){{->null}};a:get();b:a;a==b;a!=b;a==get();a!=get()");
        let (checker, _, _, snapshots) = capture(&code);
        let mut ops: Vec<_> = checker.binaries.iter().collect();
        ops.sort_by_key(|(_, op)| op.span.start);
        assert_eq!(ops.len(), 4);

        for ((&point, op), mask) in ops.into_iter().zip([2, 1, 3, 3]) {
            let [left, right] = op
                .inputs
                .map(|id| snapshots.expressions[&id].value.as_ref().unwrap());
            assert!(left.domain.null && left.domain.values.is_some());
            assert_eq!(left.domain, right.domain);
            assert!(left.origin.is_some() && right.origin.is_some());
            assert_eq!(left.origin == right.origin, mask != 3);
            let result = snapshots.expressions[&point].value.as_ref().unwrap();
            assert_eq!(result.domain.values, Some(Values::Bool(mask)), "{ty}");
            assert!(!result.domain.null && !result.control);
            assert_eq!(result.origin, Some(Origin::Expression(op.owner, point)));
            assert_eq!((result.local, result.version), (None, None));
        }
    }
}

#[test]
pub(crate) fn nullable_integer_equality_joins_disjoint_values_and_saves_reads_before_writes() {
    let code = "f:(p<boolean>,q<boolean>){a<int8><null>:=null;b<int8><null>:=null;|p|a=1;|q|b=3;a==b;a=null;b=null;a==b;a!={a=1;->a};a=={a=7;->a}}";
    let (mut checker, _, _, snapshots) = capture(code);
    let mut ops: Vec<_> = checker.binaries.iter().collect();
    ops.sort_by_key(|(_, op)| op.span.start);
    assert_eq!(ops.len(), 4);

    let span = Span::default();
    let mut integer = |n, null| {
        let mut domain = Domain::integer(n, &mut checker.flow, span).unwrap();
        domain.null = null;
        domain
    };
    let expected = [
        (integer(1, true), integer(3, true), 3),
        (Domain::NULL, Domain::NULL, 2),
        (Domain::NULL, integer(1, false), 2),
        (integer(1, false), integer(7, false), 1),
    ];
    for ((point, op), (left, right, mask)) in ops.into_iter().zip(expected) {
        let inputs = op
            .inputs
            .map(|id| &snapshots.expressions[&id].value.as_ref().unwrap().domain);
        assert_eq!(inputs, [&left, &right]);
        let result = snapshots.expressions[point].value.as_ref().unwrap();
        assert_eq!(result.domain.values, Some(Values::Bool(mask)));
        assert!(!result.domain.null);
    }
}

#[test]
pub(crate) fn nullable_integer_equality_distinguishes_stopped_missing_and_unreachable_inputs() {
    for expr in ["n==stop()", "stop()!=n"] {
        let code =
            format!("stop<never>:(){{@\"debug\".panic(\"stop\")}};n<int32><null>:null;{expr}");
        let (checker, _, _, snapshots) = capture(&code);
        let point = *checker.binaries.first_key_value().unwrap().0;
        assert!(!snapshots.rows.contains_key(&Port::Normal(point)));
        assert!(!snapshots.expressions.contains_key(&point));
    }

    let (checker, _, _, snapshots) = capture("f:(stop<never>,n<int32><null>){n!=n}");
    let point = checker.binaries.first_key_value().unwrap().0;
    let result = snapshots.expressions[point].value.as_ref().unwrap();
    assert_eq!(result.domain, Domain::BOTTOM);
    assert_eq!(result.origin, None);

    let (checker, _, _, snapshots) =
        capture("get<int32><null>:(x<float64>){->null};n<int32><null>:null;n==get(1.5)");
    let point = checker.binaries.first_key_value().unwrap().0;
    assert!(snapshots.expressions[point].value.is_none());
}

#[test]
pub(crate) fn nullable_integer_equality_reserves_full_work_and_storage_before_publication() {
    let (mut checker, _, reports, mut snapshots) =
        capture("f:(a<uint64><null>,b<uint64><null>){a!=b}");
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
        Some(Values::Bool(3))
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
        let before = format!("{snapshots:?}");
        let result = snapshots.binary_expression(point, &input, &obs, &mut checker.flow, span);
        if pass {
            assert_eq!(result.unwrap(), Some(false));
            assert_eq!(snapshots.parts, 0);
            assert_eq!(snapshots.expressions[&point], expected);
        } else {
            assert!(result.unwrap_err().message.contains("budget"));
            assert_eq!(format!("{snapshots:?}"), before);
        }
    }
}
