use super::{
    Checker, Diagnostic, Result,
    dependencies::{CoercionKind, OperationKind},
};
use crate::{ast::Span, hir::FunctionId};
use std::collections::{BTreeMap, VecDeque};

pub(super) enum Context {
    Callback(String),
    Manifest,
}

pub(super) struct Requirement {
    pub(super) target: FunctionId,
    pub(super) context: Context,
    pub(super) span: Span,
}

#[derive(Clone, Copy)]
enum Effect {
    Unresolved,
    External(usize, &'static str),
}

struct Graph {
    callers: Vec<Vec<usize>>,
    effects: Vec<Option<Effect>>,
    pending: VecDeque<usize>,
}

impl Graph {
    pub(self) fn mark(&mut self, owner: usize, effect: Effect) {
        if owner != 0
            && (self.effects[owner].is_none()
                || matches!(
                    (self.effects[owner], effect),
                    (Some(Effect::Unresolved), Effect::External(..))
                ))
        {
            self.effects[owner] = Some(effect);
            self.pending.push_back(owner);
        }
    }

    pub(self) fn propagate(&mut self) {
        while let Some(id) = self.pending.pop_front() {
            let effect = self.effects[id].unwrap();
            for index in 0..self.callers[id].len() {
                self.mark(self.callers[id][index], effect);
            }
        }
    }
}

impl Checker {
    pub(self) fn mark_writes(&mut self, graph: &mut Graph) -> Result<()> {
        let mut aliases = BTreeMap::new();
        for op in self.operations.values() {
            if op.kind == OperationKind::Bind
                && !self.proofs.mutable.contains(&op.local)
                && let Some(input) = op.input
                && matches!(self.locals[op.local], crate::hir::Type::Exclusive(_))
            {
                aliases.insert(op.local, input);
            }
        }
        for store in self.stores.values() {
            if store.owner == 0 || store.origins.complete {
                continue;
            }
            let mut point = store.target;
            let caller = loop {
                if !self.flow.spend(1) {
                    return Err(Diagnostic::unsupported(
                        "callback write origin budget exhausted",
                        store.span,
                    ));
                }
                if let Some(group) = self.group_inputs.get(&point) {
                    point = group.input;
                } else if let Some(narrow) = self.narrowings.get(&point) {
                    point = narrow.input;
                } else if let Some(borrow) = self.reborrow_ops.get(&point) {
                    point = borrow.parent;
                } else if let Some(edge) = self.coercions.get(&point)
                    && edge.kind == CoercionKind::Forward
                {
                    point = edge.input;
                } else if let Some(read) = self.local_reads.get(&point) {
                    if self.parameters.contains_key(&read.storage) {
                        break true;
                    }
                    let Some(input) = aliases.get(&read.storage) else {
                        break false;
                    };
                    point = *input;
                } else {
                    break false;
                }
            };
            let effect = if caller {
                Effect::External(store.owner, "writes through a parameter")
            } else {
                Effect::Unresolved
            };
            graph.mark(store.owner, effect);
        }
        Ok(())
    }

    pub(super) fn check_purity(&mut self) -> Result<()> {
        let Some(first) = self.purity.first() else {
            return Ok(());
        };
        let n = self.functions.len() + 1;
        let work = n * 2
            + self.invocations.len() * 4
            + self.operations.len()
            + self.stores.len()
            + self.outputs.len()
            + self.purity.len();
        if !self.flow.spend(work) {
            return Err(Diagnostic::unsupported(
                "callable effect budget exhausted",
                first.span,
            ));
        }
        if self.functions.iter().any(Option::is_none) {
            return Err(Diagnostic::unsupported(
                "incomplete callable effect graph",
                first.span,
            ));
        }
        let mut graph = Graph {
            callers: vec![Vec::new(); n],
            effects: vec![None; n],
            pending: VecDeque::new(),
        };
        for output in self.outputs.values() {
            let reason = if output.panic {
                "calls debug.panic"
            } else {
                "calls debug.print"
            };
            graph.mark(output.owner, Effect::External(output.owner, reason));
        }
        self.mark_writes(&mut graph)?;
        for call in self.invocations.values() {
            if self.erased_calls.contains(&call.site) {
                graph.mark(
                    call.owner,
                    Effect::External(call.owner, "calls a function pointer"),
                );
            } else if call.owner != 0 {
                graph.callers[call.function + 1].push(call.owner);
            }
        }
        graph.propagate();
        for item in &self.purity {
            let Some(function) = self.functions.get(item.target).and_then(Option::as_ref) else {
                return Err(Diagnostic::unsupported(
                    "incomplete callable effect target",
                    item.span,
                ));
            };
            match graph.effects[item.target + 1] {
                None => (),
                Some(Effect::Unresolved) => {
                    return Err(Diagnostic::unsupported(
                        "unresolved callback write origin",
                        item.span,
                    ));
                }
                Some(Effect::External(owner, reason)) => {
                    let source = &self.functions[owner - 1].as_ref().unwrap().name;
                    let name = &function.name;
                    return Err(match &item.context {
                        Context::Callback(binder) => Self::error(
                            "E210",
                            format!(
                                "`{name}` does not satisfy core.Pure for `{binder}` because `{source}` {reason}"
                            ),
                            item.span,
                        ),
                        Context::Manifest => super::manifest::invalid(
                            format!(
                                "manifest call to `{name}` is forbidden because `{source}` {reason}"
                            ),
                            item.span,
                        ),
                    });
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) fn checker(source: &str, name: &str) -> Checker {
        let mut checker = Checker::new();
        checker
            .block(&crate::parser::parse(source).unwrap(), None, None)
            .unwrap();
        let target = checker
            .functions
            .iter()
            .flatten()
            .find(|function| function.name == name)
            .unwrap()
            .id;
        checker.purity.push(Requirement {
            target,
            context: Context::Callback("F".into()),
            span: Span::new(2, 8),
        });
        checker
    }

    #[test]
    pub(crate) fn purity_accepts_local_scratch_checked_arithmetic_and_recursive_groups() {
        for source in [
            "f<int32>:(x<int32>){n:=x;n=n+1;->n}",
            "f<int32>:(x<int32>){n:=x;p:&!n;*p=7;->n}",
            "f<int32>:(x<int32>){->100/x}",
            "f<int32>:(x<int32>){->f(x-1)}",
            "f<(int32)->int32>;g<(int32)->int32>;g<int32>:(x<int32>){->f(x)};f<int32>:(x<int32>){->g(x)}",
            r#"d:@"debug";d.print(1);f<int32>:(x<int32>){inner<null>:(){d.print(2)};->x}"#,
            "g<int32>:(x<int32>){->x};h:g;f<int32>:(x<int32>){->h(x)}",
        ] {
            checker(source, "f")
                .check_purity()
                .unwrap_or_else(|error| panic!("{source}: {error:?}"));
        }
    }

    #[test]
    pub(crate) fn purity_rejects_transitive_effects_and_erased_calls_without_running_code() {
        for (source, cause) in [
            (
                r#"d:@"debug";show:d.print;f<null>:(){show(1)}"#,
                "debug.print",
            ),
            (
                r#"d:@"debug";g<never>:(){d.panic("stop")};f<never>:(){g()}"#,
                "debug.panic",
            ),
            (
                r#"d:@"debug";f<()->null>;g<()->null>;f<null>:(){g()};g<null>:(){f();d.print(1)}"#,
                "debug.print",
            ),
            ("f<null>:(p<&!int32>){*p=3}", "writes through a parameter"),
            (
                "f<null>:(p<&!int32>){q:p;*q=3}",
                "writes through a parameter",
            ),
            (
                "f<null>:(p<&!int32>){q<&!int32>:(&!*p);*(q)=3}",
                "writes through a parameter",
            ),
            (
                "g<null>:(p<&!int32>){*p=3};f<null>:(q<&!int32>){g(q)}",
                "writes through a parameter",
            ),
            (
                "g<int32>:(n<int32>){->n};p<(int32)->int32>:g;f<int32>:(n<int32>){->p(n)}",
                "calls a function pointer",
            ),
        ] {
            let error = checker(source, "f").check_purity().unwrap_err();
            assert_eq!(
                (error.code, error.span),
                ("E210", Span::new(2, 8)),
                "{source}: {error:?}"
            );
            assert!(
                error.message.contains(cause) && error.message.contains("core.Pure"),
                "{error:?}"
            );
        }
    }

    #[test]
    pub(crate) fn effect_limits_and_unresolved_writes_never_prove_purity() {
        let mut incomplete = checker("f<null>:(){}", "f");
        incomplete.functions[0] = None;
        assert_eq!(incomplete.check_purity().unwrap_err().code, "B001");
        let mut state = checker("f<null>:(p<&!int32>){*p=3}", "f");
        state.local_reads.clear();
        assert_eq!(state.check_purity().unwrap_err().code, "B001");
        state.flow.work = crate::flow::MAX_PROOF_WORK;
        let error = state.check_purity().unwrap_err();
        assert!(error.message.contains("budget"));
        assert_eq!(error.code, "B001");
    }
}
