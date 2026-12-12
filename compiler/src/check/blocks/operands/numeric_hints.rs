use crate::ast::{self, ExprKind, StmtKind, TypeKind};
use crate::check::{Checker, Spec, Value};
use crate::hir::Type;
use std::collections::BTreeMap;

impl Checker {
    pub(in crate::check) fn inline_numeric_operand_context(
        &mut self,
        left: &ast::Expr,
        right: &ast::Expr,
    ) -> Option<Type> {
        if self.required {
            return None;
        }

        let mut literal = ungroup(left);
        while let ExprKind::Unary { op, value } = &literal.kind
            && op == "-"
        {
            literal = ungroup(value);
        }
        let ty = self.literal_default(literal)?;
        if !matches!(ty, Type::Int { .. } | Type::Float { .. }) || !self.scalar_literal(literal) {
            return None;
        }

        let primary = self.inline_numeric_primary_hint(right)?;
        matches!(
            (ty, &primary),
            (Type::Int { .. }, Type::Int { .. }) | (Type::Float { .. }, Type::Float { .. })
        )
        .then_some(primary)
    }

    pub(self) fn inline_numeric_primary_hint(&self, expr: &ast::Expr) -> Option<Type> {
        let ExprKind::Block(block) = &ungroup(expr).kind else {
            return None;
        };

        let mut values = BTreeMap::new();
        let mut types = BTreeMap::new();
        let mut primary = None;
        for stmt in &block.stmts {
            match &stmt.kind {
                StmtKind::Emit { name: None, .. } | StmtKind::Match { .. } => {
                    let direct = self.collect_inline_primary_hint(
                        stmt,
                        block.label.as_deref(),
                        &values,
                        &types,
                        &mut primary,
                    )?;
                    if direct {
                        break;
                    }
                }
                StmtKind::Bind {
                    name, ty, value, ..
                }
                | StmtKind::Emit {
                    name: Some(name),
                    ty,
                    value,
                    ..
                } => {
                    let hint = if matches!(value.kind, ExprKind::Function { .. }) {
                        None
                    } else if let Some(ty) = ty {
                        self.inline_type_hint(ty, &types)
                    } else {
                        self.inline_value_hint(value, &values, &types)
                    };
                    values.insert(name.as_str(), hint);
                }
                StmtKind::Forward { name, .. } => {
                    values.insert(name.as_str(), None);
                }
                StmtKind::TypeAlias { name, ty, .. } => {
                    types.insert(name.as_str(), self.inline_type_hint(ty, &types));
                }
                _ => (),
            }
        }

        primary
    }

    pub(self) fn collect_inline_primary_hint(
        &self,
        stmt: &ast::Stmt,
        target: Option<&str>,
        values: &BTreeMap<&str, Option<Type>>,
        types: &BTreeMap<&str, Option<Type>>,
        primary: &mut Option<Type>,
    ) -> Option<bool> {
        match &stmt.kind {
            StmtKind::Emit {
                label,
                name: None,
                value,
                ..
            } if label.is_none() || label.as_deref() == target => {
                let ty = Self::primary_type(&self.inline_value_hint(value, values, types)?);
                if !matches!(ty, Type::Int { .. } | Type::Float { .. })
                    || primary.as_ref().is_some_and(|prior| prior != &ty)
                {
                    return None;
                }

                *primary = Some(ty);
                return Some(true);
            }
            StmtKind::Match { arms } => {
                for (_, body) in arms {
                    self.collect_inline_primary_hint(body, target, values, types, primary)?;
                }
            }
            _ => (),
        }

        Some(false)
    }

    pub(self) fn inline_type_hint(
        &self,
        expr: &ast::TypeExpr,
        types: &BTreeMap<&str, Option<Type>>,
    ) -> Option<Type> {
        let TypeKind::Name(name) = &expr.kind else {
            return None;
        };
        if let Some(hint) = types.get(name.as_str()) {
            return hint.clone();
        }

        let Spec::Data(ty) = self
            .scopes
            .iter()
            .rev()
            .find_map(|scope| scope.types.get(name))?
        else {
            return None;
        };
        Some(ty.clone())
    }

    pub(self) fn inline_value_hint(
        &self,
        expr: &ast::Expr,
        values: &BTreeMap<&str, Option<Type>>,
        types: &BTreeMap<&str, Option<Type>>,
    ) -> Option<Type> {
        let expr = ungroup(expr);
        match &expr.kind {
            ExprKind::Ascribe {
                ty,
                predicate: false,
                ..
            } => self.inline_type_hint(ty, types),
            ExprKind::Unary { op, value } if op == "-" => self
                .inline_value_hint(value, values, types)
                .map(|ty| Self::primary_type(&ty)),
            ExprKind::Binary { left, right, op }
                if matches!(op.as_str(), "+" | "-" | "*" | "/" | "%") =>
            {
                self.inline_value_hint(left, values, types)
                    .or_else(|| self.inline_value_hint(right, values, types))
                    .map(|ty| Self::primary_type(&ty))
            }
            ExprKind::Field { value, name } => {
                let ty = self.inline_value_hint(value, values, types)?;
                let ty = match ty {
                    Type::Reference(ty) => *ty,
                    ty => ty,
                };
                let Type::Record { fields, .. } = ty else {
                    return None;
                };
                fields
                    .into_iter()
                    .find(|field| &field.name == name)
                    .map(|field| field.ty)
            }
            ExprKind::Call { callee, .. } => {
                let name = ungroup(callee).spelling()?;
                if values.contains_key(name) {
                    return None;
                }

                match self.value(name, callee.span).ok()? {
                    Value::Function { result, .. } => result,
                    _ => None,
                }
            }
            _ => {
                let name = expr.spelling()?;
                if let Some(hint) = values.get(name) {
                    return hint.clone();
                }

                self.value(name, expr.span).ok()?.data_type()
            }
        }
    }
}

fn ungroup(mut expr: &ast::Expr) -> &ast::Expr {
    while let ExprKind::Group(value) = &expr.kind {
        expr = value;
    }
    expr
}
