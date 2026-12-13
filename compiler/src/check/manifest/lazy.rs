use super::{
    Checker, Constant, Evaluation, Expr, ExprKind, Kind, Node, Result, Span, Type, Value, invalid,
    members,
};
use crate::flow::FALSE;
use std::sync::Arc;

impl Evaluation {
    pub(super) fn boolean(
        &mut self,
        op: &str,
        left: &Expr,
        right: &Expr,
        span: Span,
    ) -> Result<Node> {
        let first = self.value(left, false)?;
        if self.facade && matches!(first.kind.as_ref(), Kind::Deferred) {
            return Ok(Node::new(Kind::Deferred, span));
        }
        let Kind::Scalar(Constant::Bool(value), _) = first.kind.as_ref() else {
            return Err(Checker::error(
                "E222",
                "boolean operator requires booleans",
                left.span,
            ));
        };
        let second = if *value == (op == "||") {
            if self.facade {
                return self.read(first, false, span);
            }
            let start = self.checker.purity.len();
            let reach = std::mem::replace(&mut self.checker.reach, FALSE);
            let saved = std::mem::replace(&mut self.checker.manifest_mode, super::Mode::Required);
            let checked = self.checker.expression(right, Some(&Type::Bool));
            self.checker.manifest_mode = saved;
            self.checker.reach = reach;
            let checked = checked?;
            if self.checker.purity.len() != start {
                self.checker.check_purity()?;
            }
            checked
        } else {
            let second = self.value(right, false)?;
            if self.facade && matches!(second.kind.as_ref(), Kind::Deferred) {
                return Ok(Node::new(Kind::Deferred, span));
            }
            second.scalar()?
        };
        let result = self
            .checker
            .binary_values(op, first.scalar()?, second, span)?;
        self.fold(result)
    }
}

impl Checker {
    pub(in crate::check) fn check_manifest_call(
        &mut self,
        callee: &Expr,
        span: Span,
    ) -> Result<()> {
        if let Some(kind) = self.manifest_target(callee)
            && let Kind::Effect(name) = kind.as_ref()
        {
            return Err(invalid(
                format!("{name} is forbidden in manifest evaluation"),
                span,
            ));
        }
        if matches!(self.hint_symbol(callee), Some(Value::Print | Value::Panic)) {
            return Err(invalid(
                "debug output is forbidden in manifest evaluation",
                span,
            ));
        }
        Ok(())
    }

    pub(self) fn manifest_target(&self, expr: &Expr) -> Option<Arc<Kind>> {
        let number = self.numeric_expression(expr);
        let expr = number.as_deref().unwrap_or(expr);
        match &expr.kind {
            ExprKind::Group(inner) => self.manifest_target(inner),
            ExprKind::Import(name) => Some(Arc::new(Kind::Import(name.clone()))),
            ExprKind::Name(name) => {
                match self
                    .scopes
                    .iter()
                    .rev()
                    .find_map(|scope| scope.values.get(name))?
                {
                    Value::Manifest(kind) => Some(kind.clone()),
                    _ => None,
                }
            }
            ExprKind::Field { value, name } => match self.manifest_target(value)?.as_ref() {
                Kind::Import(module) if members::effect(module, name) => {
                    Some(Arc::new(Kind::Effect(format!("{module}.{name}"))))
                }
                Kind::Fields(fields) => Some(fields.get(name)?.kind.clone()),
                _ => None,
            },
            _ => None,
        }
    }
}
