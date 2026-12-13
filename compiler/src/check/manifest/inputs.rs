use super::{Checker, Diagnostic, Evaluation, Expr, Kind, Node, Result, Type};
use crate::ast::{TypeExpr, TypeKind};

impl Node {
    pub(super) fn check_type(&self, expected: &Type) -> Result<()> {
        let mismatch = || {
            Checker::error(
                "E207",
                format!("expected manifest value of type {expected:?}"),
                self.span,
            )
        };
        match (self.kind.as_ref(), expected) {
            (Kind::List(list), Type::List { element, capacity }) => {
                if let Some(ty) = &list.ty {
                    if ty != expected {
                        return Err(mismatch());
                    }
                } else {
                    if list.items.len() != *capacity || list.items.is_empty() {
                        return Err(mismatch());
                    }
                    for item in &list.items {
                        item.check_type(element)?;
                    }
                }
            }
            (Kind::Scalar(_, _), _) => {
                Checker::expected_value(self.scalar()?, expected, self.span)?;
            }
            _ => return Err(mismatch()),
        }
        Ok(())
    }
}

impl Evaluation {
    pub(super) fn annotation(&mut self, ty: &TypeExpr) -> Result<Type> {
        if !matches!(ty.kind, TypeKind::Name(_) | TypeKind::List { .. }) {
            return Err(Diagnostic::unsupported(
                "composite manifest annotation",
                ty.span,
            ));
        }
        self.checking(|checker| checker.source_type(ty, true))
    }

    pub(super) fn typed(&mut self, expr: &Expr, ty: &Type) -> Result<Node> {
        let node = self.operand(expr, true, Some(ty))?;
        if matches!(ty, Type::List { .. }) {
            node.check_type(ty)?;
            return Ok(node);
        }
        let checked = Checker::expected_value(node.scalar()?, ty, expr.span)?;
        self.fold(checked)
    }
}
