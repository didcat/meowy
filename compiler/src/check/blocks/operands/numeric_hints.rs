use crate::ast::{self, ExprKind, StmtKind};
use crate::check::{
    Checker, Value,
    generics::{CallHint, TypeHint},
};
use crate::foundation::{BitOp, Item, Module};
use crate::hir::Type;
use std::collections::BTreeMap;

#[derive(Clone)]
enum Hint {
    Data(Type),
    Module(Module),
    Bit(BitOp),
    Function(Type),
    Template(CallHint),
}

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
                        self.inline_type_hint(&[], ty, &types)
                            .and_then(TypeHint::data)
                            .map(Hint::Data)
                    } else {
                        self.inline_hint(value, &values, &types)
                    };
                    values.insert(name.as_str(), hint);
                }
                StmtKind::Forward { name, .. } => {
                    values.insert(name.as_str(), None);
                }
                StmtKind::GenericFunction {
                    name,
                    binders,
                    value,
                    ty,
                    ..
                } => {
                    let ExprKind::Function { params, .. } = &value.kind else {
                        return None;
                    };
                    let hint = CallHint::new(binders, params, ty.as_ref(), |name| {
                        self.inline_named_type(name, &types)
                    });
                    values.insert(name.as_str(), hint.map(Hint::Template));
                }
                StmtKind::TypeAlias {
                    name, params, ty, ..
                } => {
                    types.insert(name.as_str(), self.inline_type_hint(params, ty, &types));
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
        values: &BTreeMap<&str, Option<Hint>>,
        types: &BTreeMap<&str, Option<TypeHint>>,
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
        params: &[ast::Binder],
        expr: &ast::TypeExpr,
        types: &BTreeMap<&str, Option<TypeHint>>,
    ) -> Option<TypeHint> {
        TypeHint::resolve(params, expr, |name| self.inline_named_type(name, types))
    }

    pub(self) fn inline_named_type(
        &self,
        name: &str,
        types: &BTreeMap<&str, Option<TypeHint>>,
    ) -> Option<TypeHint> {
        if let Some(hint) = types.get(name) {
            return hint.clone();
        }
        let spec = self
            .scopes
            .iter()
            .rev()
            .find_map(|scope| scope.types.get(name))?;
        TypeHint::from_spec(spec)
    }

    pub(self) fn inline_value_hint(
        &self,
        expr: &ast::Expr,
        values: &BTreeMap<&str, Option<Hint>>,
        types: &BTreeMap<&str, Option<TypeHint>>,
    ) -> Option<Type> {
        match self.inline_hint(expr, values, types)? {
            Hint::Data(ty) => Some(ty),
            _ => None,
        }
    }

    pub(self) fn inline_hint(
        &self,
        expr: &ast::Expr,
        values: &BTreeMap<&str, Option<Hint>>,
        types: &BTreeMap<&str, Option<TypeHint>>,
    ) -> Option<Hint> {
        let expr = ungroup(expr);
        let ty = match &expr.kind {
            ExprKind::Import(name) => return Module::resolve(name).map(Hint::Module),
            ExprKind::Ascribe {
                ty,
                predicate: false,
                ..
            } => self.inline_type_hint(&[], ty, types)?.data(),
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
                let ty = match self.inline_hint(value, values, types)? {
                    Hint::Module(module) => {
                        return match module.item(name)? {
                            Item::Bits(op) => Some(Hint::Bit(op)),
                            _ => None,
                        };
                    }
                    Hint::Data(Type::Reference(ty)) => *ty,
                    Hint::Data(ty) => ty,
                    _ => return None,
                };
                let Type::Record { fields, .. } = ty else {
                    return None;
                };
                fields
                    .into_iter()
                    .find(|field| &field.name == name)
                    .map(|field| field.ty)
            }
            ExprKind::Call { callee, args } | ExprKind::Dispatch { callee, args, .. } => {
                let receiver = match &expr.kind {
                    ExprKind::Dispatch { value, .. } => Some(value.as_ref()),
                    _ => None,
                };
                let (callee, explicit) = match &callee.kind {
                    ExprKind::Specialize { value, types } => {
                        (value.as_ref(), Some(types.as_slice()))
                    }
                    _ => (callee.as_ref(), None),
                };
                let count = args.len() + usize::from(receiver.is_some());
                let op = match self.inline_hint(callee, values, types)? {
                    Hint::Template(template) => {
                        let inputs = receiver.into_iter().chain(args);
                        return template
                            .primary(
                                count,
                                explicit,
                                |arg| self.inline_type_hint(&[], arg, types)?.data(),
                                |index| {
                                    self.inline_value_hint(
                                        inputs.clone().nth(index)?,
                                        values,
                                        types,
                                    )
                                },
                            )
                            .map(Hint::Data);
                    }
                    Hint::Bit(op) if explicit.is_none() => op,
                    Hint::Function(ty) if explicit.is_none() => return Some(Hint::Data(ty)),
                    _ => return None,
                };
                if count != op.arity() {
                    return None;
                }

                let inputs = if Self::is_shift(op.operator()) {
                    1
                } else {
                    op.arity()
                };
                receiver
                    .into_iter()
                    .chain(args)
                    .take(inputs)
                    .find_map(|arg| self.inline_value_hint(arg, values, types))
                    .map(|ty| Self::primary_type(&ty))
            }
            _ => {
                let name = expr.spelling()?;
                if let Some(hint) = values.get(name) {
                    return hint.clone();
                }

                match self.value(name, expr.span).ok()? {
                    Value::Module(module) => return Some(Hint::Module(module)),
                    Value::Foundation(Item::Bits(op)) => return Some(Hint::Bit(op)),
                    Value::Function { result, .. } => return result.map(Hint::Function),
                    Value::Generic(function) => return function.inline_hint().map(Hint::Template),
                    value => value.data_type(),
                }
            }
        };
        ty.map(Hint::Data)
    }
}

fn ungroup(mut expr: &ast::Expr) -> &ast::Expr {
    while let ExprKind::Group(value) = &expr.kind {
        expr = value;
    }
    expr
}
