use super::super::super::capture::tests::capture;
use super::*;

#[test]
pub(crate) fn integer_guards_supply_short_circuit_operands_and_nested_matcher_bounds() {
    for (expr, expected) in [
        ("n >= 0 && n < 0", false),
        ("n < 0 || n >= 0", true),
        ("7 != n || n == 7", true),
        ("7 == n && n != 7", false),
    ] {
        let (checker, _, _, snapshots) = capture(&format!("f:(n<int8>){{{expr}}}"));
        let right = checker.binaries.keys().next_back().unwrap();
        let value = snapshots.expressions[right].value.as_ref().unwrap();
        assert_eq!(value.domain, Domain::boolean(expected), "{expr}");
    }

    let source = "f:(n<int32>){| n >= 0 | {| n <= 9 | n};n}";
    let (checker, _, _, snapshots) = capture(source);
    let reads: Vec<_> = checker
        .local_reads
        .keys()
        .map(|point| &snapshots.expressions[point].value.as_ref().unwrap().domain)
        .collect();
    let mut flow = Flow::default();
    let span = Span::default();
    let mut expected = Domain::BOTTOM;
    for n in 0..=9 {
        expected = expected
            .join(
                &Domain::integer(n, &mut flow, span).unwrap(),
                &mut flow,
                span,
            )
            .unwrap();
    }
    assert_eq!(reads.len(), 4);
    assert_eq!(reads[2], &expected);
    assert_eq!(reads[0], reads[3]);
}

#[test]
pub(crate) fn integer_guards_keep_separately_joined_versions_with_equal_domains_distinct() {
    let source =
        "f:(a<int8>,b<int8>,c<boolean>,d<boolean>){x:=a;|c|x=b;|x < {x=a;|d|x=b;->5}| x < 5}";
    let (checker, _, _, snapshots) = capture(source);
    let (&point, guard) = snapshots
        .guards
        .iter()
        .find(|(_, guard)| guard.integer.is_some())
        .unwrap();
    let read = guard.integer.unwrap().read;
    let left = snapshots.expressions[&read].value.as_ref().unwrap();
    assert_eq!((left.version, left.origin), (None, None));
    let Value::Known(saved) = snapshots.rows[&Port::Normal(read)].after else {
        panic!()
    };
    let Value::Known(current) = snapshots.rows[&Port::Normal(point)].after else {
        panic!()
    };
    let local = left.local.unwrap();
    assert_ne!(saved, current);
    assert_eq!(
        snapshots.states[saved].get(local),
        snapshots.states[current].get(local)
    );
    let last = checker.binaries.keys().next_back().unwrap();
    let result = snapshots.expressions[last].value.as_ref().unwrap();
    assert_eq!(result.domain.values, Some(Values::Bool(3)));
}

#[test]
pub(crate) fn integer_guards_reserve_exact_branch_work_and_storage_and_reuse_unchanged_domains() {
    for (op, expected_change) in [("<=", true), ("!=", false)] {
        let (mut checker, _, _, mut snapshots) =
            capture(&format!("f:(n<uint64>){{| n {op} 15 | n}}"));
        let (&point, guard) = snapshots.guards.iter().next().unwrap();
        let edge = Edge::new(
            Port::Normal(point),
            Port::Entry(guard.input.arms[0]),
            Route::True,
        );
        let before = snapshots.rows[&edge.from].after;
        let start = checker.flow.work;
        let room = snapshots.room();
        let span = Span::default();
        let value = snapshots
            .branch(edge, before, &mut checker.flow, span)
            .unwrap();
        let cost = checker.flow.work - start;
        let used = room - snapshots.room();
        assert_eq!(before != value, expected_change);
        assert_eq!(used > 0, expected_change);
        let history = format!(
            "{:?}{:?}{:?}",
            snapshots.rows, snapshots.expressions, snapshots.guards
        );
        for (room, short) in [(used.saturating_sub(1), 0), (used, 1), (used, 0)] {
            let pass = room >= used && short == 0;
            snapshots.parts = room;
            checker.flow.full = false;
            checker.flow.work = crate::flow::MAX_PROOF_WORK - cost + short;
            let len = snapshots.states.len();
            let result = snapshots.branch(edge, before, &mut checker.flow, span);
            if pass {
                assert_eq!(snapshots.view(result.unwrap()), snapshots.view(value));
            } else {
                assert!(result.unwrap_err().message.contains("budget"));
            }
            assert_eq!(
                snapshots.states.len(),
                len + usize::from(pass && expected_change)
            );
            assert_eq!(snapshots.room(), if pass { room - used } else { room });
            assert_eq!(
                format!(
                    "{:?}{:?}{:?}",
                    snapshots.rows, snapshots.expressions, snapshots.guards
                ),
                history
            );
        }
    }
}
