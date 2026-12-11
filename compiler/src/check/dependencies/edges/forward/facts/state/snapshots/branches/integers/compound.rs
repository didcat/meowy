use super::super::super::capture::tests::{capture, capture_with};
use super::tests::domain;
use super::*;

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
        let mut expected = Domain::BOTTOM;
        for n in 0..=9 {
            expected = expected
                .join(
                    &Domain::integer(n, &mut checker.flow, span).unwrap(),
                    &mut checker.flow,
                    span,
                )
                .unwrap();
        }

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
        let saved = guard.selected.unwrap().integer.unwrap().read;
        let saved = snapshots.expressions[&saved].value.as_ref().unwrap();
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
            obs.comparisons.get_mut(&logical.right).unwrap().control = control;
        });
        let guard = snapshots
            .guards
            .values()
            .find(|guard| checker.points[guard.input.point].kind == PointKind::Match)
            .unwrap();
        assert_eq!(guard.selected.is_some(), control == Some(false));
    }

    let source = "f:(n<int8>){flag:n>=0&&n<=9;|flag|n}";
    let (checker, program, _, snapshots) = capture(source);
    let (&point, guard) = snapshots
        .guards
        .iter()
        .find(|(_, guard)| checker.points[guard.input.point].kind == PointKind::Match)
        .unwrap();
    assert!(guard.selected.is_none());
    let Some(View::Known(before)) = snapshots.after(Port::Normal(point)) else {
        panic!()
    };
    let Some(View::Known(after)) = snapshots.before(Port::Entry(guard.input.arms[0])) else {
        panic!()
    };
    let local = program.functions[0].params[0];
    assert_eq!(after.get(local), before.get(local));
}
