use super::{
    Checker, Constant, Diagnostic, Evaluation, Expr, ExprKind, Kind, Node, Result, Span, Type, hir,
};
use crate::ast::{TypeExpr, TypeKind};

impl Node {
    pub(super) fn scalar(&self) -> Result<hir::Expr> {
        let Kind::Scalar(value, ty) = self.kind.as_ref() else {
            return Err(Checker::error(
                "E207",
                "expected a scalar manifest value",
                self.span,
            ));
        };
        let mut expr = Checker::constant_expr(value.clone(), self.span);
        if let Some(ty) = ty {
            expr.ty = ty.clone();
        }
        if let Constant::Int(n) = value
            && !Checker::in_range(*n, &expr.ty)
        {
            return Err(Checker::error(
                "E216",
                format!("manifest integer {n} does not fit {:?}", expr.ty),
                self.span,
            ));
        }
        Ok(expr)
    }
}

impl Evaluation {
    pub(super) fn scalar_type(&mut self, ty: &TypeExpr) -> Result<Type> {
        if !matches!(ty.kind, TypeKind::Name(_)) {
            return Err(Diagnostic::unsupported(
                "composite manifest annotation",
                ty.span,
            ));
        }
        self.budget.charge(1, 1)?;
        self.checker.source_type(ty, false)
    }

    pub(super) fn typed(&mut self, expr: &Expr, ty: &Type) -> Result<Node> {
        let node = self.operand(expr, true, Some(ty))?;
        let checked = Checker::expected_value(node.scalar()?, ty, expr.span)?;
        self.fold(checked)
    }

    pub(super) fn fold(&self, expr: hir::Expr) -> Result<Node> {
        let value = self
            .checker
            .constant(&expr)
            .ok_or_else(|| Diagnostic::unsupported("manifest scalar evaluation", expr.span))?;
        Ok(Node::new(Kind::Scalar(value, Some(expr.ty)), expr.span))
    }

    pub(super) fn negate(
        &mut self,
        value: &Expr,
        expected: Option<&Type>,
        span: Span,
    ) -> Result<Node> {
        if let ExprKind::Int(text) = &value.kind
            && (text.literal || self.lookup(text).is_none())
        {
            if self.facade && expected.is_none() {
                let magnitude = self.value(value, false)?;
                let Kind::Scalar(Constant::Int(n), _) = magnitude.kind.as_ref() else {
                    unreachable!("unbound integer token")
                };
                return Ok(Node::new(Kind::Scalar(Constant::Int(-n), None), span));
            }
            self.budget.charge(1, 0)?;
            return self.fold(self.checker.integer(text, true, expected, span)?);
        }
        let input = self.operand(value, false, expected)?.scalar()?;
        let result = self.checker.unary_value("-", input, span)?;
        self.fold(result)
    }
}
