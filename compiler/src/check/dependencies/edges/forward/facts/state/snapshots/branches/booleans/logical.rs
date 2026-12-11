use super::super::super::capture::tests::capture;
use super::*;

mod boundaries;

pub(super) fn matcher<'a>(
    checker: &Checker,
    snapshots: &'a Snapshots,
) -> (PointId, &'a guards::Fact) {
    let (&point, guard) = snapshots
        .guards
        .iter()
        .filter(|(_, guard)| checker.points[guard.input.point].kind == PointKind::Match)
        .max_by_key(|(_, guard)| guard.input.point)
        .unwrap();
    (point, guard)
}

#[test]
pub(crate) fn scalar_logical_boolean_reads_refine_both_outcomes_with_current_identity() {
    for (prefix, merged) in [("x:b;old:x", false), ("x:=b;|c|x=true;old:x", true)] {
        for condition in [
            "true&&x",
            "false||x",
            "true&&(false||((x)~<boolean>))",
            "false||(true&&(x))",
        ] {
            let source = format!("f:(b<boolean>,c<boolean>){{{prefix};|{condition}|x;old}}");
            let (checker, _, _, snapshots) = capture(&source);
            let (_, guard) = matcher(&checker, &snapshots);
            let (&last, copy) = checker.local_reads.last_key_value().unwrap();
            let old = snapshots.expressions[&last].value.as_ref().unwrap();
            assert_eq!(old.domain.values, Some(Values::Bool(3)));

            for (arm, taken) in [(0, true), (1, false)] {
                let Some(guards::Refinement::Boolean(read)) =
                    guard.selected[arm].as_ref().unwrap().refinement
                else {
                    panic!("{condition}")
                };
                let read = snapshots.expressions[&read].value.as_ref().unwrap();
                let local = read.local.unwrap();
                assert_ne!(local, copy.local);
                assert_eq!(read.domain.values, Some(Values::Bool(3)));
                assert_eq!(read.version.is_none(), merged);
                assert_eq!(read.origin.is_none(), merged);

                let Some(View::Known(state)) = snapshots.before(Port::Entry(guard.input.arms[arm]))
                else {
                    panic!("{condition}")
                };
                assert_eq!(
                    state.get(local).unwrap().data,
                    Data::Initialized {
                        version: read.version,
                        domain: Some(Domain::boolean(taken)),
                        origin: read.origin,
                    }
                );
                assert_eq!(
                    state.get(copy.local).unwrap().data,
                    Data::Initialized {
                        version: old.version,
                        domain: Some(old.domain.clone()),
                        origin: old.origin,
                    }
                );
            }
        }
    }
}

#[test]
pub(crate) fn scalar_logical_boolean_reads_join_with_the_unrefined_skipped_path() {
    for (condition, arm, taken) in [("a&&b", 0, true), ("a||b", 1, false)] {
        let (checker, program, _, snapshots) =
            capture(&format!("f:(a<boolean>,b<boolean>){{|{condition}|b;b}}"));
        let (point, guard) = matcher(&checker, &snapshots);
        let Some(View::Known(before)) = snapshots.after(Port::Normal(point)) else {
            panic!()
        };
        for (i, path) in guard.input.arms.into_iter().enumerate() {
            let Some(View::Known(state)) = snapshots.before(Port::Entry(path)) else {
                panic!()
            };
            for &local in &program.functions[0].params {
                if i == arm {
                    assert!(matches!(
                        &state.get(local).unwrap().data,
                        Data::Initialized { domain: Some(domain), .. } if *domain == Domain::boolean(taken)
                    ));
                } else {
                    assert_eq!(state.get(local), before.get(local));
                }
            }
        }
    }
}

#[test]
pub(crate) fn scalar_logical_boolean_reads_do_not_restore_integer_constraints_from_flags() {
    let source = "f:(n<int8>){flag:n>=0&&n<=9;|true&&flag|n;flag}";
    let (checker, program, _, snapshots) = capture(source);
    let (point, guard) = matcher(&checker, &snapshots);
    let Some(View::Known(before)) = snapshots.after(Port::Normal(point)) else {
        panic!()
    };
    let n = program.functions[0].params[0];
    let flag = checker.local_reads.values().next_back().unwrap().local;
    for (path, taken) in guard.input.arms.into_iter().zip([true, false]) {
        let Some(View::Known(state)) = snapshots.before(Port::Entry(path)) else {
            panic!()
        };
        assert_eq!(state.get(n), before.get(n));
        assert!(matches!(
            &state.get(flag).unwrap().data,
            Data::Initialized { domain: Some(domain), .. } if *domain == Domain::boolean(taken)
        ));
    }
}
