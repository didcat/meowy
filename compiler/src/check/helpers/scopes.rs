use crate::ast::{Block, Expr, ExprKind, StmtKind};
use crate::check::{Checker, Result, Scope, Value, required::Budget, type_values::MAX_DEPTH};
use crate::diagnostic::Diagnostic;

#[derive(Clone, Copy)]
enum Step {
    Visit,
    Enter { end: usize },
    Leave(usize),
    Restart(usize),
}

pub(in crate::check) struct Control {
    steps: Vec<Step>,
}

impl Control {
    pub(self) fn next(&self, pc: usize) -> usize {
        match self.steps[pc] {
            Step::Visit | Step::Enter { .. } => pc + 1,
            Step::Restart(target) => target,
            Step::Leave(target) => {
                let Step::Enter { end } = self.steps[target] else {
                    unreachable!("resolved scope entry")
                };
                end
            }
        }
    }

    pub(super) fn completes(&self) -> bool {
        let mut pc = 0;
        while pc < self.steps.len() {
            let next = self.next(pc);
            if next <= pc {
                return false;
            }
            pc = next;
        }
        true
    }

    pub(in crate::check) fn evaluate(&self, budget: &mut Budget) -> Result<()> {
        let mut pc = 0;
        while pc < self.steps.len() {
            budget.charge(1, 0)?;
            pc = self.next(pc);
        }
        Ok(())
    }
}

impl Checker {
    pub(in crate::check) fn helper_scope(&mut self, block: &Block) -> Result<Control> {
        let mut steps = Vec::new();
        self.control_block(block, &mut Vec::new(), &mut steps)?;
        Ok(Control { steps })
    }

    pub(self) fn control_block(
        &mut self,
        block: &Block,
        scopes: &mut Vec<Scope>,
        steps: &mut Vec<Step>,
    ) -> Result<()> {
        if scopes.len() >= MAX_DEPTH || !self.flow.spend(block.stmts.len() + 1) {
            return Err(Diagnostic::unsupported(
                "type helper scope budget exhausted",
                block.span,
            ));
        }
        let start = steps.len();
        steps.push(Step::Enter { end: start });
        let mut scope = Scope::default();
        if let Some(name) = &block.label {
            scope.labels.insert(name.clone(), start);
        }
        scopes.push(scope);

        for stmt in &block.stmts {
            steps.push(Step::Visit);
            match &stmt.kind {
                StmtKind::Expr(Expr {
                    kind: ExprKind::Block(child),
                    ..
                }) => {
                    self.control_block(child, scopes, steps)?;
                }
                StmtKind::Expr(Expr {
                    kind: ExprKind::Call { callee, args },
                    span,
                }) => {
                    let (target, restart) = Self::helper_operation(callee, scopes)?;
                    Self::scope_arguments(args, *span)?;
                    steps.push(if restart {
                        Step::Restart(target)
                    } else {
                        Step::Leave(target)
                    });
                }
                StmtKind::Bind {
                    name,
                    ty: None,
                    mutable: false,
                    value,
                } => {
                    let (target, restart) = Self::helper_operation(value, scopes)?;
                    let scope = scopes.last_mut().unwrap();
                    if scope.values.contains_key(name) {
                        return Err(Self::error(
                            "E203",
                            format!("value `{name}` is already declared"),
                            stmt.span,
                        ));
                    }
                    scope.values.insert(
                        name.clone(),
                        Value::Control {
                            target,
                            restart,
                            owner: self.owner,
                        },
                    );
                    steps.push(Step::Visit);
                }
                _ => {
                    return Err(Diagnostic::unsupported(
                        "type helper scope statement",
                        stmt.span,
                    ));
                }
            }
        }
        scopes.pop();
        steps[start] = Step::Enter { end: steps.len() };
        Ok(())
    }

    pub(self) fn helper_operation(mut expr: &Expr, scopes: &[Scope]) -> Result<(usize, bool)> {
        while let ExprKind::Group(inner) = &expr.kind {
            expr = inner;
        }
        if let ExprKind::Field { value, name } = &expr.kind
            && let ExprKind::Label(label) = &value.kind
        {
            let target = Self::label_target(scopes, label, expr.span)?;
            let restart = Self::scope_restart(name, expr.span)?;
            return Ok((target, restart));
        }
        if let Some(name) = expr.spelling()
            && let Some(Value::Control {
                target, restart, ..
            }) = scopes.iter().rev().find_map(|scope| scope.values.get(name))
        {
            return Ok((*target, *restart));
        }
        Err(Diagnostic::unsupported(
            "type helper scope operand",
            expr.span,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check::{
        required::MAX_STEPS,
        tests::{accepts, rejects},
    };

    #[test]
    pub(crate) fn helper_scopes_follow_lexical_targets_and_ignore_discarded_tails() {
        for body in [
            "'a{'a.leave();'a.restart()}",
            "'a{'b{'a.leave()};'a.restart()}",
            "'a{stop:'a.leave;'a{stop()};'a.restart()}",
            "'a{'a{'a.leave()};'a.leave()}",
            "'a{done:'a.leave;copy:done;copy();'a.restart()}",
        ] {
            accepts(&format!(
                "f<Type>:(t<Type>){{{body};->t}};<T>:f(<uint8>);x<T>:2"
            ));
        }
        for (body, code) in [
            ("'a{'lost.leave()}", "E201"),
            ("'a{'a.other()}", "E201"),
            ("'a{'a.restart(2)}", "E212"),
            ("'a{done:'a.leave;done(2)}", "E212"),
            ("'a{done:'a.leave;done:'a.restart}", "E203"),
            ("'a{'a.leave();'lost.restart()}", "E201"),
            ("'a{n:=1;'a.restart()}", "B001"),
        ] {
            rejects(&format!("f<Type>:(){{{body};-><int8>}}"), code);
        }
        rejects("f<Type>:(){'a{'a.leave()}}", "E204");
    }

    #[test]
    pub(crate) fn helper_restart_exhausts_only_an_evaluated_root_and_restores_the_caller() {
        let definition = "f<Type>:(){'a{again:'a.restart;'b{again()}}}";
        accepts(definition);
        accepts(&format!(
            "{definition};<T>:{{ok:true||(f()==<int32>);-><int8>}}"
        ));

        let mut checker = Checker::new();
        checker
            .stmt(&crate::parser::parse(definition).unwrap().stmts[0])
            .unwrap();
        let call = crate::parser::parse("f()").unwrap();
        let StmtKind::Expr(expr) = &call.stmts[0].kind else {
            panic!()
        };
        let depth = checker.scopes.len();
        let error = checker.type_value(expr).unwrap_err();
        assert_eq!((error.code, error.span), ("E220", expr.span));
        assert!(error.message.contains("evaluation steps limit 1000000"));
        assert!(error.message.contains("stack: 0..3"));
        assert!(checker.type_work.is_none() && !checker.required);
        assert_eq!(checker.scopes.len(), depth);
        assert!(matches!(
            checker.value("f", expr.span),
            Ok(Value::Helper(_))
        ));
    }

    #[test]
    pub(crate) fn helper_leave_charges_only_the_entered_prefix() {
        let parsed = crate::parser::parse("'a{stop:'a.leave;stop();'a.restart()}").unwrap();
        let StmtKind::Expr(Expr {
            kind: ExprKind::Block(block),
            ..
        }) = &parsed.stmts[0].kind
        else {
            panic!()
        };
        let plan = Checker::new().helper_scope(block).unwrap();
        for remaining in [4, 5] {
            let mut budget = Budget {
                steps: MAX_STEPS - remaining,
                ..Budget::default()
            };
            let result = plan.evaluate(&mut budget);
            assert_eq!(result.is_ok(), remaining == 5);
            assert_eq!(budget.steps, MAX_STEPS);
        }
    }
}
