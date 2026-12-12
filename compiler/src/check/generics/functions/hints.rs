use super::{Checker, ExprKind, Pattern, Span, Spec, Type, Value};
use crate::ast::{Expr, TypeKind};
use crate::check::type_values::Work;
use crate::hir::Field;

impl Checker {
    pub(in crate::check) fn call_hint(
        &mut self,
        callee: &Expr,
        args: &[Expr],
        receiver: Option<&Expr>,
        span: Span,
    ) -> Option<Type> {
        let (target, explicit) = match &callee.kind {
            ExprKind::Specialize { value, types } => (value.as_ref(), Some(types)),
            _ => (callee, None),
        };
        let function = match self.hint_symbol(target)? {
            Value::Generic(function) => function,
            Value::Function { result, .. }
                if explicit.is_none()
                    && receiver.is_none()
                    && self.value_name(callee).is_some() =>
            {
                return result;
            }
            _ => return None,
        };
        if args.len() + usize::from(receiver.is_some()) != function.params.len() {
            return None;
        }
        let types = if let Some(explicit) = explicit {
            if explicit.len() != function.binders.len() {
                return None;
            }
            let mut types = Vec::new();
            for arg in explicit {
                let TypeKind::Name(name) = &arg.kind else {
                    return None;
                };
                let Spec::Data(ty) = self.named_spec(name, arg.span).ok()? else {
                    return None;
                };
                types.push(ty);
            }
            types
        } else {
            let args = receiver.into_iter().chain(args).collect::<Vec<_>>();
            self.infer_arguments(&function, &args, span, None).ok()?
        };
        function.signature.result.as_ref()?.hint(
            &|index| types.get(index),
            &mut Work::default(),
            span,
        )
    }
}

impl Pattern {
    pub(super) fn hint<'a>(
        &self,
        lookup: &impl Fn(usize) -> Option<&'a Type>,
        work: &mut Work,
        span: Span,
    ) -> Option<Type> {
        work.spend(span).ok()?;
        Some(match self {
            Self::Scalar(ty) => ty.clone(),
            Self::Param(index) => {
                let ty = lookup(*index)?;
                work.visit_type(ty, span, false).ok()?;
                ty.clone()
            }
            Self::List(item, capacity) => Type::List {
                element: Box::new(item.hint(lookup, work, span)?),
                capacity: *capacity,
            },
            Self::Reference(inner, mutable) => {
                let ty = Box::new(inner.hint(lookup, work, span)?);
                if *mutable {
                    Type::Exclusive(ty)
                } else {
                    Type::Reference(ty)
                }
            }
            Self::Record { primary, fields } => {
                let primary = Box::new(primary.hint(lookup, work, span)?);
                let fields = fields
                    .iter()
                    .map(|(name, (ty, mutable))| {
                        Some(Field {
                            name: name.clone(),
                            ty: ty.hint(lookup, work, span)?,
                            mutable: *mutable,
                        })
                    })
                    .collect::<Option<Vec<_>>>()?;
                Type::Record { primary, fields }
            }
            Self::Union(members) => {
                let members = members
                    .iter()
                    .map(|ty| ty.hint(lookup, work, span))
                    .collect::<Option<Vec<_>>>()?;
                Type::union(members)
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::StmtKind;
    use crate::check::tests::{accepts, rejects};

    #[test]
    pub(crate) fn generic_result_hints_preserve_type_context_without_driving_inference() {
        for body in [
            "x:1+id<uint8>(7);v<uint8>:x",
            "n<int8>:1;x:2+id(n);v<int8>:x",
            "n<int8>:1;x:2+n.(id);v<int8>:x",
            "x:id(id(2));v<int32>:x",
            "x:id(id<int16>(7));v<int16>:x",
            "wrap<:T><{x<T>}>:(x<T>){->x:x};n<int8>:1;v:1+wrap(n).x;z<int8>:v",
            "<X>:id<uint8>(1/0)<>;v<X>:7",
        ] {
            accepts(&format!("id<:T>:(x<T>){{->x}};{body}"));
        }
        rejects("id<:T>:(x<T>){->x};v<int8>:id(1)", "E207");
        rejects("id<:T>:(x<T>){->x};v:256+id<uint8>(1)", "E216");
    }

    #[test]
    pub(crate) fn generic_result_lookup_never_specializes_or_evaluates_type_arguments() {
        let mut checker = Checker::new();
        let tree = crate::parser::parse(
            "id<:T>:(x<T>){->x};id<uint8>(1/0);id(1);id<({bad:1/0;-><int32>})>(7)",
        )
        .unwrap();
        checker.stmt(&tree.stmts[0]).unwrap();
        let points = checker.points.len();
        for (stmt, expected) in tree.stmts[1..].iter().zip([
            Some(Type::Int {
                bits: 8,
                signed: false,
            }),
            Some(Type::Int {
                bits: 32,
                signed: true,
            }),
            None,
        ]) {
            let StmtKind::Expr(expr) = &stmt.kind else {
                panic!()
            };
            assert_eq!(checker.hint(expr), expected);
            assert_eq!(checker.points.len(), points);
            assert!(checker.invocations.is_empty() && checker.instances.is_empty());
            assert!(checker.functions.is_empty() && checker.type_work.is_none());
        }
    }
}
