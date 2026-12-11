use super::super::super::capture::tests::capture;
use super::compound::set;
use super::tests::domain;
use super::*;

#[test]
pub(crate) fn compound_outcomes_join_replacement_values_with_skipped_writes() {
    for (condition, arm) in [("x==1||x=={x=42;->5}", 0), ("x!=1&&x!={x=42;->5}", 1)] {
        let (mut checker, _, _, snapshots) =
            capture(&format!("f:(n<int8>){{x:=n;|{condition}|x;x}}"));
        let guard = snapshots
            .guards
            .values()
            .find(|guard| checker.points[guard.input.point].kind == PointKind::Match)
            .unwrap();
        let local = checker.local_reads.values().next_back().unwrap().local;
        let span = Span::default();
        let arms: [(usize, &[i128], bool); 2] = [(arm, &[1, 42], false), (1 - arm, &[42], true)];
        for (arm, values, unique) in arms {
            let Some(View::Known(state)) = snapshots.before(Port::Entry(guard.input.arms[arm]))
            else {
                panic!()
            };
            assert_eq!(
                domain(state, local),
                &set(values.iter().copied(), &mut checker.flow, span)
            );
            let Data::Initialized {
                version, origin, ..
            } = &state.get(local).unwrap().data
            else {
                panic!()
            };
            assert_eq!((version.is_some(), origin.is_some()), (unique, unique));
        }
    }
}

#[test]
pub(crate) fn compound_outcomes_keep_missing_live_operand_histories_unavailable() {
    for condition in ["n==1||(1.0==1.0)", "n!=1&&(1.0==1.0)"] {
        let (checker, _, _, snapshots) = capture(&format!("f:(n<int8>){{|{condition}|n;n}}"));
        let guard = snapshots
            .guards
            .values()
            .find(|guard| checker.points[guard.input.point].kind == PointKind::Match)
            .unwrap();
        assert_eq!(guard.authority, guards::Authority::Unknown);
        assert!(guard.selected.iter().all(Option::is_none));
        for arm in guard.input.arms {
            assert_eq!(snapshots.before(Port::Entry(arm)), Some(View::Missing));
        }
    }
}

#[test]
pub(crate) fn compound_outcomes_publish_multiple_joins_atomically_at_exact_limits() {
    let source = "f:(n<int8>){x<int8>:=0;|n==1||(n==5||n=={x=42;->9})|n;x}";
    let (mut checker, program, _, mut snapshots) = capture(source);
    let (&point, guard) = snapshots
        .guards
        .iter()
        .find(|(_, guard)| checker.points[guard.input.point].kind == PointKind::Match)
        .unwrap();
    assert_eq!(guard.selected[0].as_ref().unwrap().bypasses.len(), 2);
    let edge = Edge::new(
        Port::Normal(point),
        Port::Entry(guard.input.arms[0]),
        Route::True,
    );
    let before = snapshots.rows[&edge.from].after;
    let span = Span::default();
    let start = checker.flow.work;
    let room = snapshots.room();
    let len = snapshots.states.len();
    let result = snapshots
        .branch(edge, before, &mut checker.flow, span)
        .unwrap();
    let cost = checker.flow.work - start;
    let used = room - snapshots.room();
    assert!(used > 0);
    assert_eq!(snapshots.states.len(), len + 1);

    let Some(View::Known(state)) = snapshots.view(result) else {
        panic!()
    };
    let n = program.functions[0].params[0];
    let x = checker.local_reads.values().next_back().unwrap().local;
    assert_eq!(domain(state, n), &set([1, 5, 9], &mut checker.flow, span));
    assert_eq!(domain(state, x), &set([0, 42], &mut checker.flow, span));

    for (room, short, pass) in [(used - 1, 0, false), (used, 1, false), (used, 0, true)] {
        snapshots.parts = room;
        checker.flow.full = false;
        checker.flow.work = crate::flow::MAX_PROOF_WORK - cost + short;
        let saved = format!("{snapshots:?}");
        let len = snapshots.states.len();

        let next = snapshots.branch(edge, before, &mut checker.flow, span);
        if pass {
            assert_eq!(snapshots.view(next.unwrap()), snapshots.view(result));
            assert_eq!(snapshots.room(), 0);
            assert_eq!(snapshots.states.len(), len + 1);
        } else {
            assert!(next.unwrap_err().message.contains("budget"));
            assert_eq!(format!("{snapshots:?}"), saved);
        }
    }
}
