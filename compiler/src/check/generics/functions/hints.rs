use super::{
    Argument, Checker, Diagnostic, ExprKind, Function, Pattern, Result, Span, Type, TypeExpr, Value,
};
use crate::ast::Expr;
use crate::check::generics::{CallHint, TypeHint};
use crate::check::type_values::Work;
use crate::hir::Field;

impl Function {
    pub(in crate::check) fn inline_hint(&self) -> Option<CallHint> {
        CallHint::new(&self.binders, &self.params, self.result.as_ref(), |name| {
            TypeHint::from_spec(self.signature.types.get(name)?)
        })
    }
}

impl Checker {
    pub(in crate::check) fn extent_hint(&self, expr: &Expr) -> Result<usize> {
        if let ExprKind::Int(text) = &expr.kind
            && self.numeric_name(expr).is_none()
            && let crate::hir::ExprKind::Int(value) =
                self.integer(text, false, None, expr.span)?.kind
            && let Ok(capacity) = usize::try_from(value)
        {
            return Ok(capacity);
        }
        Err(Diagnostic::unsupported(
            "computed list capacity hint",
            expr.span,
        ))
    }

    pub(self) fn argument_hints(
        &mut self,
        function: &Function,
        args: &[TypeExpr],
        values: &[&Expr],
    ) -> Option<Vec<Argument>> {
        let docs = self.documentation.take();
        let saved = self.type_work.replace(Work {
            ordinary: true,
            hint: true,
            ..Work::default()
        });
        let types = self.explicit_arguments(function, args, values).ok();
        self.type_work = saved;
        self.documentation = docs;
        types
    }

    pub(self) fn size_receiver(&mut self, value: &Expr) -> bool {
        match self.hint_symbol(value) {
            Some(Value::Manifest(input)) => {
                return matches!(input.as_ref(), crate::check::manifest::Kind::List(_));
            }
            Some(Value::FileModule { .. }) => return false,
            _ => {}
        }
        match self.hint(value) {
            Some(Type::String | Type::List { .. }) => true,
            Some(Type::Reference(ty)) => matches!(*ty, Type::List { .. }),
            _ => false,
        }
    }

    pub(in crate::check) fn call_hint(
        &mut self,
        callee: &Expr,
        args: &[Expr],
        receiver: Option<&Expr>,
        span: Span,
    ) -> Option<Type> {
        if receiver.is_none()
            && args.is_empty()
            && let ExprKind::Field { value, name } = &callee.kind
            && name == "size"
            && self.size_receiver(value)
        {
            return Self::primitive("usize");
        }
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
        let args = receiver.into_iter().chain(args).collect::<Vec<_>>();
        let types = if let Some(explicit) = explicit {
            if explicit.len() != function.binders.len() {
                return None;
            }
            self.argument_hints(&function, explicit, &args)?
        } else {
            self.infer_arguments(&function, &args, span, None).ok()?
        };
        function.signature.result.as_ref()?.hint(
            &|index| types.get(index).and_then(Argument::data),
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
            "<Small<:T>>:<T>;x:1+id<Small<uint8>>(2);v<uint8>:x",
            "<Box<:T>>:<{x<T>}>;x:2+id<Box<int8>>({->x:3}).x;v<int8>:x",
            "<Box<:T>>:<{x<T>}>;x:2+id<Box<Box<int8>>>({->x:{->x:3}}).x.x;v<int8>:x",
            "<Rows<:T>>:<T[2]>;2:1;x:1+id<Rows<int8>>([4,3])[1];v<int8>:x",
            "x:1+id<uint8[2]>([3,4])[1];v<uint8>:x",
            "x:1+id<{n<int8>}>({->n:2}).n;v<int8>:x",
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
        rejects(
            "id<:T>:(x<T>){->x};<Rows<:T>>:<T[2]>;2:1;x:1+id<Rows<int8>>([2,3])[1]",
            "E212",
        );
        rejects("id<:T>:(x<T>){->x};v:256+id<uint8>(1)", "E216");
    }

    #[test]
    pub(crate) fn structured_argument_hints_leave_outer_work_and_runtime_points_unchanged() {
        let mut checker = Checker::new();
        let tree = crate::parser::parse(
            "<List<:T>>:<T[2]>;id<:T>:(x<T>){->x};id<List<uint8>>([1]);id<int8[1/0]>([]);id<List<({bad:1/0;-><int32>})>>([]);id<Missing>(1)",
        ).unwrap();
        for stmt in &tree.stmts[..2] {
            checker.stmt(stmt).unwrap();
        }
        let points = checker.points.len();
        checker
            .required_root(tree.span, |checker| {
                checker.type_work.as_mut().unwrap().logical.types =
                    crate::check::required::MAX_TYPES;
                for (index, stmt) in tree.stmts[2..].iter().enumerate() {
                    let StmtKind::Expr(expr) = &stmt.kind else {
                        panic!()
                    };
                    let hint = checker.hint(expr);
                    if index == 0 {
                        assert_eq!(
                            hint,
                            Some(Type::List {
                                element: Box::new(Type::Int {
                                    bits: 8,
                                    signed: false
                                }),
                                capacity: 2,
                            })
                        );
                    } else {
                        assert_eq!(hint, None);
                    }
                    let work = checker.type_work.as_ref().unwrap();
                    assert_eq!(work.logical.types, crate::check::required::MAX_TYPES);
                    assert!(!work.hint && work.logical.failure.is_none());
                    assert_eq!(checker.points.len(), points);
                    assert!(checker.invocations.is_empty() && checker.instances.is_empty());
                }
                Ok(())
            })
            .unwrap();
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
