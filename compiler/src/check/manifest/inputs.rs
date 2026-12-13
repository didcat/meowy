use super::{Checker, Diagnostic, Evaluation, Expr, Kind, Node, Result, Type};
use crate::ast::{Span, TypeExpr, TypeKind};
use crate::hir::Field;

pub(super) fn field_type<'a>(fields: &'a [Field], name: &str, span: Span) -> Result<&'a Type> {
    let index = fields
        .binary_search_by(|field| field.name.as_str().cmp(name))
        .map_err(|_| {
            Checker::error(
                "E207",
                format!("field `{name}` is not in the expected record"),
                span,
            )
        })?;
    Ok(&fields[index].ty)
}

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
            (Kind::Fields(values), Type::Record { primary, fields }) => {
                if **primary != Type::Null || expected.has_mutable_fields() {
                    return Err(Diagnostic::unsupported(
                        "manifest argument record with a primary or mutable fields",
                        self.span,
                    ));
                }
                if fields.len() != values.len() {
                    return Err(mismatch());
                }
                for field in fields {
                    let item = values.get(&field.name).ok_or_else(mismatch)?;
                    item.check_type(&field.ty)?;
                }
            }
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
    pub(super) fn facade_type(&self, ty: &TypeExpr) -> Option<Type> {
        let TypeKind::Name(name) = &ty.kind else {
            return None;
        };
        if let Some(ty) = self.aliases.iter().rev().find_map(|scope| scope.get(name)) {
            return ty.clone();
        }
        let crate::check::Spec::Data(ty) = self.checker.scopes.first()?.types.get(name)? else {
            return None;
        };
        Some(ty.clone())
    }

    pub(super) fn annotation(&mut self, ty: &TypeExpr) -> Result<Type> {
        if !matches!(
            ty.kind,
            TypeKind::Name(_) | TypeKind::List { .. } | TypeKind::Record { .. }
        ) {
            return Err(Diagnostic::unsupported(
                "composite manifest annotation",
                ty.span,
            ));
        }
        self.checking(|checker| checker.source_type(ty, true))
    }

    pub(super) fn typed(&mut self, expr: &Expr, ty: &Type) -> Result<Node> {
        let node = self.operand(expr, true, Some(ty))?;
        if matches!(node.kind.as_ref(), Kind::Deferred) {
            return Err(Diagnostic::unsupported(
                "unresolved facade input to a manifest helper",
                expr.span,
            ));
        }
        if matches!(ty, Type::List { .. } | Type::Record { .. }) {
            node.check_type(ty).map_err(|mut error| {
                if error.code == "E207" {
                    error.span = expr.span;
                }
                error
            })?;
            return Ok(node);
        }
        let checked = Checker::expected_value(node.scalar()?, ty, expr.span)?;
        self.fold(checked)
    }
}
