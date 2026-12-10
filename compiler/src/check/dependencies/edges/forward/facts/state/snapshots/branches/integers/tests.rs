use super::super::super::capture::tests::{capture, capture_with};
use super::*;

pub(super) fn domain(state: &State, local: hir::LocalId) -> &Domain {
    let Data::Initialized {
        domain: Some(domain),
        ..
    } = &state.get(local).unwrap().data
    else {
        panic!()
    };
    domain
}

#[test]
pub(crate) fn integer_guard_edges_admit_exactly_the_canonical_values_in_both_operand_orders() {
    for op in ["==", "!=", "<", "<=", ">", ">="] {
        for reversed in [true, false] {
            let (left, right) = if reversed { ("7", "n") } else { ("n", "7") };
            let (_, program, _, snapshots) =
                capture(&format!("f:(n<int8>){{| {left} {op} {right} | n}}"));
            let local = program.functions[0].params[0];
            let guard = snapshots.guards.values().next().unwrap();
            let read = guard.integer.unwrap().read;
            let saved = snapshots.expressions[&read].value.as_ref().unwrap();
            for (arm, taken) in guard.input.arms.into_iter().zip([true, false]) {
                let Some(View::Known(state)) = snapshots.before(Port::Entry(arm)) else {
                    panic!()
                };
                let Data::Initialized {
                    version, origin, ..
                } = state.get(local).unwrap().data
                else {
                    panic!()
                };
                assert_eq!((version, origin), (saved.version, saved.origin));
                for n in -128..=127 {
                    let (a, b) = if reversed { (7, n) } else { (n, 7) };
                    let yes = match op {
                        "==" => a == b,
                        "!=" => a != b,
                        "<" => a < b,
                        "<=" => a <= b,
                        ">" => a > b,
                        ">=" => a >= b,
                        _ => unreachable!(),
                    };
                    let interior = op == "==" && !taken || op == "!=" && taken;
                    let mut flow = Flow::default();
                    let span = Span::default();
                    let value = Domain::integer(n, &mut flow, span).unwrap();
                    assert_eq!(
                        value.fits(domain(state, local), &mut flow, span).unwrap(),
                        interior || yes == taken
                    );
                }
            }
            let Some(View::Known(join)) = snapshots.after(Port::Normal(guard.input.point)) else {
                panic!()
            };
            assert_eq!(domain(join, local), &saved.domain);
        }
    }
}

#[test]
pub(crate) fn integer_guards_preserve_the_current_cell_after_right_hand_effects() {
    for (effect, stable, mask) in [("other=42", true, 2), ("x=n", false, 3), ("x=42", false, 1)] {
        let source = format!("f:(n<int8>){{x:=n;other<int8>:=0;|x < {{{effect};->5}}| x < 5}}");
        let (checker, _, _, snapshots) = capture(&source);
        let guard = snapshots.guards.values().next().unwrap();
        let saved = snapshots.expressions[&guard.integer.unwrap().read]
            .value
            .as_ref()
            .unwrap();
        let last = checker.binaries.keys().next_back().unwrap();
        let result = snapshots.expressions[last].value.as_ref().unwrap();
        assert_eq!(result.domain.values, Some(Values::Bool(mask)), "{effect}");
        let Some(View::Known(state)) = snapshots.before(Port::Entry(guard.input.arms[0])) else {
            panic!()
        };
        let Data::Initialized { version, .. } = state.get(saved.local.unwrap()).unwrap().data
        else {
            panic!()
        };
        assert_eq!(saved.version == version, stable);
    }
}

#[test]
pub(crate) fn integer_guards_refine_sparse_merged_reads_and_withhold_dependent_constraints() {
    let source = "f:(b<boolean>){x<int8>:=1;|b|x=3;|x!=1|x==3}";
    for dependent in [false, true] {
        let (checker, _, _, snapshots) = capture_with(source, |obs| {
            if dependent {
                let guard = obs
                    .guards
                    .values_mut()
                    .max_by_key(|guard| guard.point)
                    .unwrap();
                guard.control = Some(true);
            }
        });
        let last = checker.binaries.keys().next_back().unwrap();
        let result = snapshots.expressions[last].value.as_ref().unwrap();
        assert_eq!(
            result.domain.values,
            Some(Values::Bool(if dependent { 3 } else { 2 }))
        );
        let read = snapshots.expressions[&checker.binaries[last].inputs[0]]
            .value
            .as_ref()
            .unwrap();
        assert_eq!((read.version, read.origin), (None, None));
    }
}
