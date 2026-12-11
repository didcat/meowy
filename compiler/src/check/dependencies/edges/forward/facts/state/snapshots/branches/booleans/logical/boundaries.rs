use super::super::super::super::capture::tests::capture_with;
use super::*;

#[test]
pub(crate) fn scalar_logical_boolean_reads_keep_missing_and_dependent_inputs_unavailable() {
    for dependent in [false, true] {
        let source = "f:(b<boolean>){|true&&(b)|b}";
        let (checker, _, _, snapshots) = capture_with(source, |obs| {
            let right = Port::Normal(obs.logical.values().next().unwrap().right);
            if dependent {
                obs.forwarded.get_mut(&right).unwrap().control = true;
            } else {
                obs.forwarded.remove(&right).unwrap();
            }
        });
        let (_, guard) = matcher(&checker, &snapshots);
        let authority = if dependent {
            guards::Authority::Dependent
        } else {
            guards::Authority::Unknown
        };
        assert_eq!(guard.authority, authority);
        assert!(guard.selected.iter().all(Option::is_none));
        for arm in guard.input.arms {
            assert_eq!(snapshots.before(Port::Entry(arm)), Some(View::Missing));
        }
    }
}

#[test]
pub(crate) fn scalar_logical_boolean_reads_reject_an_equal_merged_cell_from_a_later_state() {
    let source = "f:(a<boolean>,c<boolean>){x:=a;|c|x=true;|true&&x|x;x=a;|c|x=true;|true&&x|x}";
    let (mut checker, _, _, mut snapshots) = capture(source);
    let mut guards = snapshots
        .guards
        .iter()
        .filter_map(|(&point, guard)| Some((point, guard, guard.selected[0].as_ref()?)))
        .collect::<Vec<_>>();
    guards.sort_unstable_by_key(|(_, guard, _)| guard.input.point);
    let [(point, guard, old), (_, _, new)] = guards.as_slice() else {
        panic!()
    };
    let old_state = old.state.unwrap();
    let new_state = new.state.unwrap();
    let Some(guards::Refinement::Boolean(read)) = old.refinement else {
        panic!()
    };
    let read = snapshots.expressions[&read].value.as_ref().unwrap();
    let local = read.local.unwrap();
    assert_eq!(read.version, None);
    assert_ne!(old_state, new_state);
    assert_eq!(
        snapshots.states[old_state].get(local),
        snapshots.states[new_state].get(local)
    );

    let point = *point;
    let edge = Edge::new(
        Port::Normal(point),
        Port::Entry(guard.input.arms[0]),
        Route::True,
    );
    let before = snapshots.rows[&edge.from].after;
    snapshots.guards.get_mut(&point).unwrap().selected[0]
        .as_mut()
        .unwrap()
        .state = Some(new_state);
    let saved = format!("{snapshots:?}");
    let error = snapshots
        .branch(edge, before, &mut checker.flow, Span::default())
        .unwrap_err();
    assert!(error.message.contains("identity"));
    assert_eq!(format!("{snapshots:?}"), saved);
}

#[test]
pub(crate) fn scalar_logical_boolean_reads_reserve_refinement_and_join_atomically() {
    let (mut checker, _, _, mut snapshots) = capture("f:(a<boolean>,b<boolean>){|a||b|b}");
    let (point, guard) = matcher(&checker, &snapshots);
    let selected = guard.selected[0].as_ref().unwrap();
    assert!(matches!(
        selected.refinement,
        Some(guards::Refinement::Boolean(_))
    ));
    assert_eq!(selected.bypasses.len(), 1);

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
    assert_eq!(snapshots.view(result), snapshots.view(before));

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
