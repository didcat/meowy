use super::{Capability, Checker, Diagnostic, ExprKind, Function, Pattern, Result, Type, Value};
use crate::ast::Expr;
use crate::hir::{FunctionId, ReferenceMode};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(in crate::check) enum Argument {
    Data(Type),
    Callable {
        targets: BTreeMap<usize, FunctionId>,
        erased: bool,
        params: Vec<Type>,
        result: Type,
    },
}

impl Argument {
    pub(super) fn combine(&mut self, input: Self) -> bool {
        let (
            Self::Callable {
                targets,
                erased,
                params,
                result,
            },
            Self::Callable {
                targets: incoming,
                erased: pointer,
                params: args,
                result: out,
            },
        ) = (self, input)
        else {
            return false;
        };
        if *erased != pointer
            || *params != args
            || *result != out
            || (!pointer && targets.values().next() != incoming.values().next())
        {
            return false;
        }
        targets.extend(incoming);
        true
    }

    pub(super) fn data(&self) -> Option<&Type> {
        match self {
            Self::Data(ty) => Some(ty),
            Self::Callable { .. } => None,
        }
    }
}

impl Function {
    pub(super) fn callback(&self, param: &Pattern) -> Option<(usize, Option<ReferenceMode>)> {
        let (base, mode) = match param {
            Pattern::Reference(inner, false) => (inner.as_ref(), Some(ReferenceMode::Shared)),
            Pattern::Reference(inner, true) => (inner.as_ref(), Some(ReferenceMode::Exclusive)),
            ty => (ty, None),
        };
        let Pattern::Param(index) = base else {
            return None;
        };
        self.signature.bounds[*index]
            .iter()
            .any(|bound| matches!(bound, Capability::Call(_) | Capability::Pure))
            .then_some((*index, mode))
    }
}

impl Checker {
    pub(super) fn callback_argument(
        &mut self,
        function: &Function,
        index: usize,
        position: usize,
        expected: Option<ReferenceMode>,
        input: &Expr,
        explicit: bool,
    ) -> Result<Argument> {
        let mut expr = input;
        while let ExprKind::Group(inner) = &expr.kind {
            expr = inner;
        }
        let (target, mode) = match &expr.kind {
            ExprKind::Unary { op, value } if op == "&" => {
                (value.as_ref(), Some(ReferenceMode::Shared))
            }
            ExprKind::Unary { op, value } if op == "&!" => {
                (value.as_ref(), Some(ReferenceMode::Exclusive))
            }
            _ => (expr, None),
        };
        if expected != mode {
            return Err(Self::error(
                "E212",
                "callback argument has the wrong borrow mode",
                input.span,
            ));
        }
        let binder = &function.binders[index];
        let bounds = &function.signature.bounds[index];
        let (id, erased, params, result) = match self.symbol(target)? {
            Some(Value::Function {
                id,
                erased,
                params,
                result: Some(result),
            }) => (id, erased, params, result),
            Some(Value::Generic(_)) => {
                return Err(Self::argument_error(Self::template_initializer(input.span)));
            }
            Some(value) if value.data_type().is_some() => {
                return Err(Self::error(
                    if explicit { "E212" } else { "E210" },
                    format!(
                        "argument for `{}` lacks the required callable capability",
                        binder.name
                    ),
                    input.span,
                ));
            }
            _ if self.scalar_literal(target) => {
                return Err(Self::error(
                    if explicit { "E212" } else { "E210" },
                    format!(
                        "literal cannot satisfy the callable requirement on `{}`",
                        binder.name
                    ),
                    input.span,
                ));
            }
            _ => {
                return Err(Diagnostic::unsupported(
                    "generic callback arguments",
                    input.span,
                ));
            }
        };
        if mode == Some(ReferenceMode::Exclusive) {
            return Err(Self::error(
                "E305",
                "an exclusive callback borrow requires a mutable binding",
                input.span,
            ));
        }
        for ty in params.iter().chain(std::iter::once(&result)) {
            crate::borrow_contract::type_weight(ty, &mut self.flow, input.span)?;
        }
        if explicit {
            if !erased && (mode.is_some() || self.environments.contains_key(&id)) {
                return Err(Self::error(
                    "E212",
                    "a borrowed item or closure cannot convert to the required pointer",
                    input.span,
                ));
            }
        } else if erased {
            Self::require_pointer(binder, bounds, &params, &result, input.span)?;
        } else {
            Self::require_signature(binder, bounds, &params, &result, input.span)?;
        }
        Ok(Argument::Callable {
            targets: BTreeMap::from([(position, id)]),
            erased: erased || explicit,
            params,
            result,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::StmtKind;
    use crate::check::tests::rejects;

    const PREFIX: &str = r#"
c : @"core"
apply<:F : c.Call<(int32) -> int32>><int32> : (f <&F>, n <int32>) { -> f(n) }
id <int32> : (x <int32>) { -> x }
alias : id
inc <int32> : (x <int32>) { -> x + 1 }
pointer <(int32) -> int32> : id
"#;

    #[test]
    pub(crate) fn inferred_callbacks_keep_item_identity_and_pointer_erasure_without_calls() {
        let tree = crate::parser::parse(&format!(
            "{PREFIX}apply(&id,1);apply(&alias,2);apply(&inc,3);apply(&pointer,4)"
        ))
        .unwrap();
        let mut checker = Checker::new();
        checker.block_start(&tree, None, None, false).unwrap();
        for stmt in &tree.stmts[..6] {
            checker.stmt(stmt).unwrap();
        }
        let Value::Generic(function) = checker.value("apply", tree.span).unwrap() else {
            panic!()
        };
        let points = checker.points.len();
        for (stmt, expected) in
            tree.stmts[6..]
                .iter()
                .zip([(0, false), (0, false), (1, false), (0, true)])
        {
            let StmtKind::Expr(expr) = &stmt.kind else {
                panic!()
            };
            let ExprKind::Call { args, .. } = &expr.kind else {
                panic!()
            };
            let inferred = checker
                .infer_arguments(&function, &args.iter().collect::<Vec<_>>(), expr.span, None)
                .unwrap();
            let [
                Argument::Callable {
                    targets, erased, ..
                },
            ] = inferred.as_slice()
            else {
                panic!()
            };
            assert_eq!((targets[&0], *erased), expected);
        }
        assert_eq!(checker.points.len(), points);
        assert!(checker.invocations.is_empty() && checker.purity.is_empty());
    }

    #[test]
    pub(crate) fn specialized_callers_share_only_the_same_target_and_erasure_mode() {
        let source =
            format!("{PREFIX}apply(&id,1);apply(&alias,2);apply(&inc,3);apply(&pointer,4)");
        let program = crate::compile(&source).unwrap();
        assert_eq!(program.functions.len(), 5);
        let mut checker = Checker::new();
        checker
            .block(&crate::parser::parse(&source).unwrap(), None, None)
            .unwrap();
        let targets = checker
            .invocations
            .values()
            .filter(|call| call.owner == 0)
            .map(|call| call.function)
            .collect::<Vec<_>>();
        assert_eq!(targets, [2, 2, 3, 4]);
        assert_eq!(checker.instances.len(), 3);
        for call in checker.invocations.values() {
            let target = checker.functions[call.function].as_ref().unwrap();
            assert_eq!(call.args.len(), 1);
            assert_eq!(target.params.len(), call.args.len());
        }
    }

    #[test]
    pub(crate) fn callback_purity_follows_concrete_calls_and_preserves_the_argument_span() {
        let prefix = format!(
            "{PREFIX}<Unary>:<(int32)->int32>;pure<:F:c.Call<Unary>&c.Pure><int32>:(f<&F>,n<int32>){{->f(n)}};d:@\"debug\";"
        );
        for (body, cause) in [
            ("run<int32>:(n<int32>){d.print(n);->n}", "debug.print"),
            ("run<int32>:(n<int32>){d.panic(\"stop\")}", "debug.panic"),
            (
                "noisy<int32>:(n<int32>){d.print(n);->n};run<int32>:(n<int32>){->noisy(n)}",
                "noisy",
            ),
            ("run<int32>:(n<int32>){->pointer(n)}", "function pointer"),
            ("run<int32>:(n<int32>){->apply(&inc,n)}", "apply"),
            (
                "run<(int32)->int32>;next<(int32)->int32>;run<int32>:(x<int32>){->next(x)};next<int32>:(x<int32>){d.print(x);->run(x)}",
                "next",
            ),
        ] {
            let source = format!("{prefix}{body};pure(&run,1)");
            let error = crate::compile(&source).unwrap_err().remove(0);
            assert_eq!(error.code, "E210", "{source}: {error:?}");
            assert!(error.message.contains(cause), "{error:?}");
            assert_eq!(&source[error.span.start..error.span.end], "&run");
        }
        for body in [
            "run<int32>:(x<int32>){v:=x;p:&!v;*p=x+1;->v}",
            "run<int32>:(x<int32>){->pure(&inc,x)}",
            "run<int32>:(x<int32>){debug<null>:(){d.print(1)};->x}",
        ] {
            crate::compile(&format!("{prefix}{body};pure(&run,1)")).unwrap();
        }
    }

    #[test]
    pub(crate) fn repeated_pointer_binders_retain_targets_per_parameter_position() {
        let source = format!(
            r#"{PREFIX}
second <(int32) -> int32> : inc
compose <:F : c.Call<(int32) -> int32>><int32> : (a <&F>, n <int32>, b <&F>) {{ -> a(b(n)) }}
compose(&pointer, 7, &second)
compose(&second, 8, &pointer)
compose(&pointer, 9, &second)
"#
        );
        let mut checker = Checker::new();
        checker
            .block(&crate::parser::parse(&source).unwrap(), None, None)
            .unwrap();
        assert_eq!(checker.instances.len(), 2);
        for ((_, key), id) in &checker.instances {
            let [
                Argument::Callable {
                    erased: true,
                    targets,
                    ..
                },
            ] = key.as_slice()
            else {
                panic!()
            };
            assert_eq!(targets.keys().copied().collect::<Vec<_>>(), [0, 2]);
            let calls: Vec<_> = checker
                .invocations
                .values()
                .filter(|call| call.owner == id + 1)
                .map(|call| call.function)
                .collect();
            assert_eq!(calls, [targets[&2], targets[&0]]);
        }
        for args in ["&id,7,&inc", "&id,7,&pointer"] {
            rejects(&format!("{source}compose({args})"), "E212");
        }
    }

    #[test]
    pub(crate) fn explicit_signatures_check_both_the_requirement_and_the_supplied_value() {
        let prefix = format!(
            r#"{PREFIX}
<Unary> : <(int32) -> int32>
invoke <:F : c.CallOnce<Unary>><int32> : (f <F>) {{ -> f(7) }}
pure <:F : c.Call<Unary> & c.Pure><int32> : (f <&F>) {{ -> f(7) }}
"#
        );
        for body in [
            "invoke<Unary>(inc)",
            "invoke<(int32)->int32>(pointer)",
            "apply<Unary>(&pointer,1)",
            "<Result>:apply<Unary>(&pointer,1/0)<>;n<Result>:7",
            "echo<:F:c.Call<Unary>,:T><T>:(f<&F>,x<T>){f(7);->x};n:echo<Unary,uint8>(&pointer,255);v<uint8>:n",
        ] {
            crate::compile(&format!("{prefix}{body}")).unwrap();
        }
        for (body, code) in [
            ("invoke<(uint8)->int32>(inc)", "E210"),
            ("other<int32>:(n<int8>){->7};invoke<Unary>(other)", "E212"),
            ("x:3;invoke<Unary>(x)", "E212"),
            ("n:2;add:(x<int32>){->x+n};invoke<Unary>(add)", "E212"),
            ("pure<Unary>(&pointer)", "E210"),
            ("apply<Unary>(&pointer,1,2)", "E212"),
        ] {
            rejects(&format!("{prefix}{body}"), code);
        }
    }

    #[test]
    pub(crate) fn callback_inputs_check_the_signature_value_and_access_mode() {
        for (body, code) in [
            ("f<int32>:(x<int8>){->7};apply(&f,2)", "E210"),
            ("f<uint8>:(x<int32>){->7};apply(&f,2)", "E210"),
            ("f<int32>:(){->7};apply(&f,2)", "E210"),
            ("n:7;apply(&n,2)", "E210"),
            ("apply(id,2)", "E212"),
            ("apply(&missing,2)", "E201"),
            ("apply(&id)", "E212"),
            (
                "twice<:F:c.Call<()->int32>><int32>:(a<&F>,b<&F>){->a()};f<int32>:(){->1};g<int32>:(){->1};twice(&f,&g)",
                "E212",
            ),
            (
                "use<:F:c.CallMut<(int32)->int32>><int32>:(f<&!F>){->f(1)};use(&!id)",
                "E305",
            ),
            (
                "pure<:F:c.Call<(int32)->int32>&c.Pure><int32>:(f<&F>){->f(1)};p:pointer;pure(&p)",
                "E210",
            ),
        ] {
            rejects(&format!("{PREFIX}{body}"), code);
        }
    }
}
