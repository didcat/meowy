use super::super::super::capture::tests::{capture, capture_with};
use super::tests::domain;
use super::*;

pub(super) fn set(values: impl IntoIterator<Item = i128>, flow: &mut Flow, span: Span) -> Domain {
    let mut domain = Domain::BOTTOM;
    for n in values {
        let value = Domain::integer(n, flow, span).unwrap();
        domain = domain.join(&value, flow, span).unwrap();
    }
    domain
}

#[test]
pub(crate) fn compound_guards_narrow_the_selected_arm_and_preserve_joins() {
    for (condition, arm) in [
        ("n >= 0 && n <= 9", 0),
        ("n < 0 || n > 9", 1),
        ("(0 <= n && (9 >= n))~<boolean>", 0),
        ("b && (n >= 0 && n <= 9)", 0),
        ("b || (n < 0 || n > 9)", 1),
        ("(b && n >= 0) && n <= 9", 0),
        ("(b || n < 0) || n > 9", 1),
    ] {
        let source = format!("digit:(n<int32>,b<boolean>){{|{condition}|n;n}}");
        let (mut checker, program, _, snapshots) = capture(&source);
        let guard = snapshots
            .guards
            .values()
            .find(|guard| checker.points[guard.input.point].kind == PointKind::Match)
            .unwrap();
        let local = program.functions[0].params[0];
        let span = Span::default();
        let expected = set(0..=9, &mut checker.flow, span);

        let Some(View::Known(selected)) = snapshots.before(Port::Entry(guard.input.arms[arm]))
        else {
            panic!("{condition}")
        };
        assert_eq!(domain(selected, local), &expected, "{condition}");
        for port in [
            Port::Entry(guard.input.arms[1 - arm]),
            Port::Normal(guard.input.point),
        ] {
            let Some(View::Known(state)) = snapshots.after(port) else {
                panic!("{condition}")
            };
            let declared = Domain::declared(&program.locals[local], &mut checker.flow, span)
                .unwrap()
                .unwrap();
            assert_eq!(domain(state, local), &declared, "{condition}");
        }
    }
}

#[test]
pub(crate) fn compound_guards_preserve_replacement_values_and_skip_stale_reads() {
    for (op, left, right, arm) in [("&&", ">=", "<=", 0), ("||", "<", ">", 1)] {
        let source = format!("f:(n<int8>){{x:=n;|x {left} 0 {op} x {right} {{x=42;->9}}|x}}");
        let (mut checker, _, _, snapshots) = capture(&source);
        let guard = snapshots
            .guards
            .values()
            .find(|guard| checker.points[guard.input.point].kind == PointKind::Match)
            .unwrap();
        let Some(guards::Refinement::Integer(test)) =
            guard.selected[arm].as_ref().unwrap().refinement
        else {
            panic!()
        };
        let saved = snapshots.expressions[&test.read].value.as_ref().unwrap();
        let Some(View::Known(state)) = snapshots.before(Port::Entry(guard.input.arms[arm])) else {
            panic!()
        };
        let local = saved.local.unwrap();
        let Data::Initialized { version, .. } = &state.get(local).unwrap().data else {
            panic!()
        };
        assert_ne!(*version, saved.version);
        assert_eq!(
            domain(state, local),
            &Domain::integer(42, &mut checker.flow, Span::default()).unwrap()
        );
    }
}

#[test]
pub(crate) fn compound_guards_require_a_direct_independent_logical_result() {
    for control in [Some(false), Some(true), None] {
        let source = "f:(n<int8>){|n>=0&&n<=9|n}";
        let (checker, _, _, snapshots) = capture_with(source, |obs| {
            let logical = obs.logical.values().next().unwrap();
            obs.binary_results.get_mut(&logical.right).unwrap().control = control;
        });
        let guard = snapshots
            .guards
            .values()
            .find(|guard| checker.points[guard.input.point].kind == PointKind::Match)
            .unwrap();
        assert_eq!(
            guard.selected.iter().any(Option::is_some),
            control == Some(false)
        );
    }

    let source = "f:(n<int8>){flag:n>=0&&n<=9;|flag|n}";
    let (checker, program, _, snapshots) = capture(source);
    let (&point, guard) = snapshots
        .guards
        .iter()
        .find(|(_, guard)| checker.points[guard.input.point].kind == PointKind::Match)
        .unwrap();
    assert!(guard.selected.iter().all(Option::is_none));
    let Some(View::Known(before)) = snapshots.after(Port::Normal(point)) else {
        panic!()
    };
    let Some(View::Known(after)) = snapshots.before(Port::Entry(guard.input.arms[0])) else {
        panic!()
    };
    let local = program.functions[0].params[0];
    assert_eq!(after.get(local), before.get(local));
}

#[test]
pub(crate) fn compound_guards_reserve_the_selected_branch_atomically_after_unrelated_writes() {
    let source = "f:(n<int32>){x<int32>:=0;|n>=0&&n<={x=42;->9}|n;x}";
    let (mut checker, program, _, mut snapshots) = capture(source);
    let (&point, guard) = snapshots
        .guards
        .iter()
        .find(|(_, guard)| checker.points[guard.input.point].kind == PointKind::Match)
        .unwrap();
    let edge = Edge::new(
        Port::Normal(point),
        Port::Entry(guard.input.arms[0]),
        Route::True,
    );
    let before = snapshots.rows[&edge.from].after;
    let span = Span::default();
    let start = checker.flow.work;
    let room = snapshots.room();
    let result = snapshots
        .branch(edge, before, &mut checker.flow, span)
        .unwrap();
    let cost = checker.flow.work - start;
    let used = room - snapshots.room();
    assert!(used > 0);

    let Some(View::Known(state)) = snapshots.view(result) else {
        panic!()
    };
    let read = checker.local_reads.values().next_back().unwrap();
    assert_eq!(
        domain(state, program.functions[0].params[0]),
        &set(0..=9, &mut checker.flow, span)
    );
    assert_eq!(
        domain(state, read.local),
        &Domain::integer(42, &mut checker.flow, span).unwrap()
    );

    for (room, short, pass) in [(used - 1, 0, false), (used, 1, false), (used, 0, true)] {
        snapshots.parts = room;
        checker.flow.full = false;
        checker.flow.work = crate::flow::MAX_PROOF_WORK - cost + short;
        let saved = format!("{snapshots:?}");

        let next = snapshots.branch(edge, before, &mut checker.flow, span);
        if pass {
            assert_eq!(snapshots.view(next.unwrap()), snapshots.view(result));
            assert_eq!(snapshots.room(), 0);
        } else {
            assert!(next.unwrap_err().message.contains("budget"));
            assert_eq!(format!("{snapshots:?}"), saved);
        }
    }
}

#[test]
pub(crate) fn compound_guards_join_only_paths_producing_the_selected_outcome() {
    let cases: &[(&str, usize, &[i128])] = &[
        ("n == 1 || n == 5", 0, &[1, 5]),
        ("n != 1 && n != 5", 1, &[1, 5]),
        ("(n == 1 || (n == 5 || n == 9))~<boolean>", 0, &[1, 5, 9]),
        ("n != 1 && (n != 5 && n != 9)", 1, &[1, 5, 9]),
        ("n == 1 || (n >= 0 && n == 5)", 0, &[1, 5]),
        ("n != 1 && (n < 5 || n > 5)", 1, &[1, 5]),
        ("(n == 1 || n == 5) && n >= 0", 0, &[1, 5]),
        ("n == 1 || false", 0, &[1]),
        ("n != 1 && true", 1, &[1]),
        ("false || n == 5", 0, &[5]),
        ("true && n != 5", 1, &[5]),
    ];
    for &(condition, arm, values) in cases {
        let (mut checker, program, _, snapshots) =
            capture(&format!("f:(n<int8>){{|{condition}|n;n}}"));
        let guard = snapshots
            .guards
            .values()
            .find(|guard| checker.points[guard.input.point].kind == PointKind::Match)
            .unwrap();
        let Some(View::Known(state)) = snapshots.before(Port::Entry(guard.input.arms[arm])) else {
            panic!("{condition}")
        };
        let local = program.functions[0].params[0];
        let expected = set(values.iter().copied(), &mut checker.flow, Span::default());
        assert_eq!(domain(state, local), &expected, "{condition}");
    }
}
