use super::{Checker, Expr, Result, Type};
use crate::check::PointKind;
use crate::flow::Guard;
use crate::hir;

pub(in crate::check) enum Input {
    Literal(Guard),
    Checked {
        root: hir::PointId,
        source: hir::PointId,
        value: hir::Expr,
        control: bool,
    },
}

impl Checker {
    pub(super) fn generic_input(&mut self, arg: &Expr, expected: Option<&Type>) -> Result<Input> {
        self.with_continuation(arg.span, "expression", |checker| {
            let (root, (source, value)) =
                checker.with_point_id(PointKind::Expr, arg.span, |checker| {
                    checker.with_point_id(PointKind::expression(arg), arg.span, |checker| {
                        checker.expression_value(arg, expected)
                    })
                })?;
            Ok(Input::Checked {
                root,
                source,
                value,
                control: checker.control,
            })
        })
    }
}

impl Input {
    pub(super) fn evidence(&self, skipped: bool) -> Option<&Type> {
        let Self::Checked { value, .. } = self else {
            return None;
        };
        if skipped && let hir::ExprKind::Block(block) = &value.kind {
            let mut primary = None;
            for stmt in &block.stmts {
                match stmt {
                    hir::Stmt::Bind { value, .. } | hir::Stmt::Expr(value) => {
                        if value.ty == Type::Never {
                            return Some(&value.ty);
                        }
                    }
                    hir::Stmt::Emit {
                        target,
                        field: None,
                        value,
                        ..
                    } if *target == block.id && primary.is_none() => {
                        primary = Some(&value.ty);
                    }
                    _ => return None,
                }
            }
            return primary.or(Some(&Type::Null));
        }
        Some(&value.ty)
    }

    pub(in crate::check) fn finish(
        self,
        checker: &mut Checker,
        arg: &Expr,
        ty: &Type,
    ) -> Result<(hir::PointId, hir::Expr)> {
        match self {
            Self::Literal(reach) => {
                let saved = std::mem::replace(&mut checker.reach, reach);
                let result = checker.expr_point(arg, Some(ty));
                checker.reach = saved;
                result
            }
            Self::Checked {
                root,
                source,
                value,
                control,
            } => {
                let saved = std::mem::replace(&mut checker.control, control);
                let result =
                    checker.coerced_at(Some(root), value, Some(ty), Some(source), arg.span);
                checker.control = saved;
                result.map(|value| (root, value))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check::tests::{accepts, rejects};

    #[test]
    pub(crate) fn inferred_calls_check_effectful_inputs_once_and_retain_invocation_order() {
        let source = r#"d:@"debug";first<:T>:(a<T>,b<T>){->a};v:first(255,{d.print(1);n<uint8>:2;->n});x<uint8>:v"#;
        accepts(source);
        let mut checker = Checker::new();
        checker
            .block(&crate::parser::parse(source).unwrap(), None, None)
            .unwrap();
        assert_eq!(checker.outputs.len(), 1);
        assert_eq!(checker.invocations.len(), 1);
        let call = checker.invocations.values().next().unwrap();
        assert_eq!(call.args.len(), 2);
        assert!(checker.points[call.args[0]].span.start < checker.points[call.args[1]].span.start);
        assert!(
            call.args
                .iter()
                .all(|id| checker.points[*id].parent == Some(call.point))
        );
    }

    #[test]
    pub(crate) fn inferred_inputs_supply_arithmetic_records_and_block_types() {
        for source in [
            "id<:T>:(x<T>){->x};x:id(1+2);v<int32>:x",
            "id<:T>:(x<T>){->x};x:id({->a:2;->b:false});v<int32>:x.a",
            "id<:T>:(x<T>){->x};x:id({->n:7;->true});v<int32>:x.n",
            "first<:T>:(a<T>,b<T>){->a};x:first({n<uint8>:1;->n},255);v<uint8>:x",
            "<Pair<:T>>:<{a<T>;b<T>}>;id<:T><Pair<T>>:(x<Pair<T>>){->x};p:id({->a:1;->b:2});v<int32>:p.a",
            "f<:T>:(a<T><null>,b<T>){->b};x:f({->1},{->2});v<int32>:x",
            "id<:T>:(x<T>){->x};x:id(id({->1}));v<int32>:x",
        ] {
            accepts(source);
        }
        rejects("id<:T>:(x<T>){->x};x:id(1/0)", "E107");
        rejects(
            "first<:T>:(a<T>,b<T>){->a};x:first(256,{n<uint8>:1;->n})",
            "E216",
        );
        rejects("first<:T>:(a<T>,b<T>){->a};x:first({->1},{->true})", "E212");
    }

    #[test]
    pub(crate) fn skipped_block_evidence_never_restores_runtime_reach() {
        let start = r#"d:@"debug";first<:T>:(a<T>,b<T>){->a};first(d.panic("stop"),"#;
        let source = format!("{start}{{d.print(0);n<uint8>:7;->n}})");
        accepts(&source);
        let mut checker = Checker::new();
        checker
            .block(&crate::parser::parse(&source).unwrap(), None, None)
            .unwrap();
        assert_eq!(checker.reach, crate::flow::FALSE);
        assert_eq!(checker.proofs.calls[&0], crate::flow::FALSE);
        assert_eq!(checker.proofs.emissions[&0], crate::flow::FALSE);
        assert_eq!(
            checker.functions[0].as_ref().unwrap().result,
            Type::Int {
                bits: 8,
                signed: false
            }
        );
        rejects(&format!(r#"{start}{{d.panic("again");->7}})"#), "E212");
        rejects(&format!(r#"{start}{{->a:7;->3}})"#), "B001");
    }
}
