use super::{Body, Capability, Checker, Diagnostic, Expr, ExprKind, Pattern, Result};

impl Body<'_> {
    pub(super) fn read_projection(&mut self, expr: &Expr) -> Result<Pattern> {
        let (ty, borrowed) = self.projection(expr)?;
        if ty.satisfies(&Capability::Copy, self.bounds) {
            return Ok(ty);
        }
        if borrowed {
            return Err(Checker::error(
                "E210",
                format!(
                    "copying `{}` from a borrow requires memory.Copy",
                    ty.describe(self.binders)
                ),
                expr.span,
            ));
        }
        Err(Diagnostic::unsupported(
            "partial moves from generic records",
            expr.span,
        ))
    }

    pub(self) fn projection(&mut self, expr: &Expr) -> Result<(Pattern, bool)> {
        self.work.spend(expr.span)?;
        match &expr.kind {
            ExprKind::Group(value) => self.projection(value),
            ExprKind::Unary { op, value } if op == "*" => {
                let (ty, _) = self.projection(value)?;
                let Pattern::Reference(inner, _) = ty else {
                    return Err(Checker::error(
                        "E222",
                        "dereference requires a safe reference",
                        expr.span,
                    ));
                };
                Ok((*inner, true))
            }
            ExprKind::Field { value, name } => {
                let (base, borrowed) = self.projection(value)?;
                let (base, borrowed) = match base {
                    Pattern::Reference(inner, false) => (*inner, true),
                    other => (other, borrowed),
                };
                let Pattern::Record { mut fields, .. } = base else {
                    return Err(Checker::error(
                        "E201",
                        format!("type has no field `{name}`"),
                        expr.span,
                    ));
                };
                let (field, _) = fields.remove(name).ok_or_else(|| {
                    Checker::error("E201", format!("unknown record field `{name}`"), expr.span)
                })?;
                Ok((field, borrowed))
            }
            _ => Ok((self.binding_value(expr, false)?, false)),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::check::tests::{accepts, rejects};

    #[test]
    pub(crate) fn borrowed_projection_checks_only_the_selected_constituent() {
        let prelude = r#"m:@"memory";<D<:K,:V>>:<{key<K>;value<V>}>;"#;
        for body in [
            "copy<:T:m.Copy>:(v<&T>){->*v};n:1;x:copy(&n)",
            "read<:T:m.Copy>:(v<&!T>){a:*v;->*v};n:=3;r:read(&!n);n=7",
            "key<:K:m.Copy,:V><K>:(p<&D<K,V>>){->p.key}",
            "key<:K:m.Copy,:V><K>:(p<&D<K,V>>){->(*p).key}",
            "key<:K:m.Copy,:V><K>:(p<D<K,V>>){->p.key}",
            "key<:K:m.Copy,:V><K>:(p<&{entry<D<K,V>>}>){->p.entry.key}",
            "key<:K,:V><&K>:(p<&D<&K,V>>){->p.key}",
        ] {
            accepts(&format!("{prelude}{body}"));
        }
        for (body, code, at) in [
            ("copy<:T>:(p<&T>){->*p}", "E210", "*p"),
            ("copy<:T:m.Copy>:(p<T>){->*p}", "E222", "*p"),
            ("key<:K,:V><K>:(p<&D<K,V>>){->p.key}", "E210", "p.key"),
            (
                "val<:K:m.Copy,:V><V>:(p<&D<K,V>>){->p.value}",
                "E210",
                "p.value",
            ),
            (
                "key<:K:m.Copy,:V><K>:(p<&D<K,V>>){->p.other}",
                "E201",
                "p.other",
            ),
            (
                "key<:K:m.Copy,:V><K>:(p<&D<K,V>>){->p.key.other}",
                "E201",
                "p.key.other",
            ),
            ("key<:K,:V><K>:(p<D<K,V>>){->p.key}", "B001", "p.key"),
        ] {
            let source = format!("{prelude}{body}");
            let error = crate::compile(&source).unwrap_err().remove(0);
            assert_eq!(error.code, code, "{source}");
            assert_eq!(&source[error.span.start..error.span.end], at);
        }
    }

    #[test]
    pub(crate) fn copied_references_remain_bounded_by_the_input() {
        let copy = r#"m:@"memory";copy<:T:m.Copy>:(v<&T>){->*v};"#;
        accepts(&format!("{copy}n:=7;r:&n;x:copy(&r);v:*x;n=9"));
        rejects(&format!("{copy}n:=7;r:&n;x:copy(&r);n=9;v:*x"), "E302");
        rejects(
            &format!("{copy}view:{{n:7;r:&n;->copy(&r)}};v:*view"),
            "E303",
        );
    }
}
