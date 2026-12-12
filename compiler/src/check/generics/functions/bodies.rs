use super::{Binder, Checker, Diagnostic, Param, Pattern, Result, Signature, StmtKind};
use crate::ast::{Block, Expr, ExprKind, Span};
use crate::check::type_values::Work;
use crate::hir::Type;
use std::collections::BTreeMap;

struct Binding {
    ty: Pattern,
    moved: bool,
}

struct Body<'a> {
    checker: &'a mut Checker,
    binders: &'a [Binder],
    scopes: Vec<BTreeMap<String, Binding>>,
    work: Work,
}

impl Pattern {
    pub(self) fn copyable(&self) -> bool {
        match self {
            Self::Param(_) => false,
            Self::Scalar(ty) => ty.is_copy(),
            Self::Reference(_, mutable) => !mutable,
            Self::List(element, _) => element.copyable(),
            Self::Record { primary, fields } => {
                primary.copyable() && fields.values().all(|(field, _)| field.copyable())
            }
            Self::Union(members) => members.iter().all(Self::copyable),
        }
    }
}

impl Checker {
    pub(super) fn generic_body(
        &mut self,
        signature: &Signature,
        binders: &[Binder],
        params: &[Param],
        block: &Block,
    ) -> Result<Pattern> {
        let mut body = Body {
            checker: self,
            binders,
            scopes: vec![BTreeMap::new()],
            work: Work::default(),
        };
        for (param, ty) in params.iter().zip(&signature.params) {
            let ty = ty.copy_for(&mut body.work, param.span)?;
            body.bind(&param.name, ty, false, param.span)?;
        }
        let value = body.block(block)?;
        if let Some(expected) = &signature.result
            && !expected.accepts(&value)
        {
            return Err(Self::error(
                if !block
                    .stmts
                    .iter()
                    .any(|stmt| matches!(stmt.kind, StmtKind::Emit { .. }))
                {
                    "E204"
                } else {
                    "E207"
                },
                "generic function body does not initialize the declared result",
                block.span,
            ));
        }
        Ok(value)
    }
}

impl Body<'_> {
    pub(self) fn bind(&mut self, name: &str, ty: Pattern, moved: bool, span: Span) -> Result<()> {
        let scope = self.scopes.last_mut().unwrap();
        if scope.contains_key(name) {
            return Err(Checker::error(
                "E203",
                format!("duplicate binding `{name}`"),
                span,
            ));
        }
        scope.insert(name.into(), Binding { ty, moved });
        Ok(())
    }

    pub(self) fn block(&mut self, block: &Block) -> Result<Pattern> {
        self.scopes.push(BTreeMap::new());
        let mut primary = None;
        let mut fields = BTreeMap::new();
        for stmt in &block.stmts {
            self.work.spend(stmt.span)?;
            match &stmt.kind {
                StmtKind::Emit {
                    label: None,
                    name,
                    ty: None,
                    mutable,
                    value,
                } => {
                    let ty = self.expression(value)?;
                    if let Some(name) = name {
                        if fields.contains_key(name) {
                            return Err(Checker::error(
                                "E205",
                                "duplicate result field",
                                stmt.span,
                            ));
                        }
                        let alias = ty.copy_for(&mut self.work, stmt.span)?;
                        self.bind(name, alias, true, stmt.span)?;
                        fields.insert(name.clone(), (ty, *mutable));
                    } else if primary.replace(ty).is_some() {
                        return Err(Checker::error(
                            "E205",
                            "duplicate primary result",
                            stmt.span,
                        ));
                    }
                }
                StmtKind::Bind {
                    name,
                    ty: None,
                    mutable: false,
                    value,
                } => {
                    let ty = self.expression(value)?;
                    self.bind(name, ty, false, stmt.span)?;
                }
                StmtKind::Expr(expr) => {
                    self.expression(expr)?;
                }
                _ => {
                    return Err(Diagnostic::unsupported(
                        "generic function statement",
                        stmt.span,
                    ));
                }
            }
        }
        self.scopes.pop();
        let primary = primary.unwrap_or(Pattern::Scalar(Type::Null));
        if fields.is_empty() {
            return Ok(primary);
        }
        if matches!(primary, Pattern::Record { .. } | Pattern::Param(_)) {
            return Err(Diagnostic::unsupported(
                "generic primary composition",
                block.span,
            ));
        }
        Ok(Pattern::Record {
            primary: Box::new(primary),
            fields,
        })
    }

    pub(self) fn expression(&mut self, expr: &Expr) -> Result<Pattern> {
        self.work.spend(expr.span)?;
        match &expr.kind {
            ExprKind::Group(value) => self.expression(value),
            ExprKind::Block(block) => self.block(block),
            ExprKind::Call { callee, .. } => self.call(callee, expr.span),
            _ => {
                let Some(name) = expr.spelling() else {
                    return Err(Diagnostic::unsupported(
                        "generic body expression",
                        expr.span,
                    ));
                };
                if let Some(binding) = self
                    .scopes
                    .iter_mut()
                    .rev()
                    .find_map(|scope| scope.get_mut(name))
                {
                    if binding.moved && !binding.ty.copyable() {
                        return Err(Checker::error(
                            "E210",
                            format!("repeated use of `{name}` requires memory.Copy"),
                            expr.span,
                        ));
                    }
                    binding.moved = true;
                    return binding.ty.copy_for(&mut self.work, expr.span);
                }
                if matches!(expr.kind, ExprKind::Name(_)) {
                    self.checker.value(name, expr.span)?;
                }
                Err(Diagnostic::unsupported(
                    "generic body captures or literals",
                    expr.span,
                ))
            }
        }
    }

    pub(self) fn call(&self, mut callee: &Expr, span: Span) -> Result<Pattern> {
        while let ExprKind::Group(value) = &callee.kind {
            callee = value;
        }
        if let Some(name) = callee.spelling()
            && let Some(binding) = self.scopes.iter().rev().find_map(|scope| scope.get(name))
        {
            let (ty, required) = match &binding.ty {
                Pattern::Reference(inner, false) => (inner.as_ref(), "Call"),
                Pattern::Reference(inner, true) => (inner.as_ref(), "CallMut"),
                ty => (ty, "CallOnce"),
            };
            if let Pattern::Param(index) = ty {
                let binder = &self.binders[*index].name;
                return Err(Checker::error(
                    "E210",
                    format!("calling `{name}` requires core.{required} on `{binder}`"),
                    span,
                ));
            }
            return Err(Checker::error(
                "E212",
                format!("`{name}` is not callable"),
                span,
            ));
        }
        Err(Diagnostic::unsupported("calls in generic bodies", span))
    }
}

#[cfg(test)]
mod tests {
    use crate::check::tests::rejects;

    #[test]
    pub(crate) fn unconstrained_generic_calls_require_the_correct_access_capability() {
        for (arg, required) in [("F", "CallOnce"), ("&F", "Call"), ("&!F", "CallMut")] {
            let source = format!("apply<:F><int32>:(f<{arg}>){{->f(1)}}");
            let error = crate::compile(&source).unwrap_err().remove(0);
            assert_eq!(error.code, "E210");
            assert!(error.message.contains(&format!("core.{required} on `F`")));
            assert_eq!(&source[error.span.start..error.span.end], "f(1)");
        }
        rejects(
            "<Ref<:F>>:<&F>;apply<:T><int32>:(f<Ref<T>>){g:f;->g(1)}",
            "E210",
        );
        rejects("apply<:T><int32>:(n<int32>){->n(1)}", "E212");
    }

    #[test]
    pub(crate) fn generic_bodies_check_moves_aliases_and_record_fields_even_when_unused() {
        for (source, code) in [
            ("f<:T>:(x<T>){->missing}", "E201"),
            ("f<:T>:(x<T>){}", "E204"),
            ("f<:T>:(x<T>){n:x}", "E204"),
            ("f<:T>:(x<T>,y<T>){->x;->y}", "E205"),
            ("f<:T>:(x<T>){a:x;->x}", "E210"),
            ("f<:T><{a<T>;b<T>}>:(x<T>){->{->a:x;->b:x}}", "E210"),
            ("f<:T><{a<T>;b<T>}>:(x<T>){->a:x;->b:a}", "E210"),
            ("f<:A,:B><{a<A>;b<B>}>:(x<A>,y<B>){->a:y;->b:x}", "E207"),
            ("f<:A,:B><{a<A>;b<B>}>:(x<A>,y<B>){->a:x;->a:y}", "E205"),
        ] {
            rejects(source, code);
        }
    }
}
