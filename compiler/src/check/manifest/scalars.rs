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

    pub(super) fn fold(&self, expr: hir::Expr) -> Result<Node> {
        let value = self
            .checker
            .constant(&expr)
            .or_else(|| float_result(&expr))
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
        let input = self.operand(value, false, expected)?;
        if self.facade && matches!(input.kind.as_ref(), Kind::Deferred) {
            return Ok(Node::new(Kind::Deferred, span));
        }
        let result = self.checker.unary_value("-", input.scalar()?, span)?;
        self.fold(result)
    }

    pub(super) fn binary(
        &mut self,
        op: &str,
        left: &Expr,
        right: &Expr,
        expected: Option<&Type>,
        span: Span,
    ) -> Result<Node> {
        if self.facade {
            self.value(left, false)?;
            self.value(right, false)?;
            return Ok(Node::new(Kind::Deferred, span));
        }
        let context = self
            .checker
            .hint(left)
            .or_else(|| self.checker.hint(right))
            .or_else(|| {
                if matches!(op, "==" | "!=" | "<" | ">" | "<=" | ">=") {
                    None
                } else {
                    expected.cloned()
                }
            });
        let first = self.operand(left, false, context.as_ref())?;
        if matches!(first.kind.as_ref(), Kind::Fields(_) | Kind::List(_)) {
            return Err(Diagnostic::unsupported(
                "aggregate operators in manifests",
                span,
            ));
        }
        let first = first.scalar()?;
        let second = self.operand(right, false, Some(&first.ty))?.scalar()?;
        let result = self.checker.binary_values(op, first, second, span)?;
        self.fold(result)
    }
}

pub(super) fn float_result(expr: &hir::Expr) -> Option<Constant> {
    let hir::ExprKind::Binary {
        op, left, right, ..
    } = &expr.kind
    else {
        return None;
    };
    let (hir::ExprKind::Float(a), hir::ExprKind::Float(b), Type::Float { bits }) =
        (&left.kind, &right.kind, &left.ty)
    else {
        return None;
    };
    let (a, b) = (*a, *b);
    Some(match (op.as_str(), bits) {
        ("+", 32) => Constant::Float(f64::from(a as f32 + b as f32)),
        ("-", 32) => Constant::Float(f64::from(a as f32 - b as f32)),
        ("*", 32) => Constant::Float(f64::from(a as f32 * b as f32)),
        ("/", 32) => Constant::Float(f64::from(a as f32 / b as f32)),
        ("+", 64) => Constant::Float(a + b),
        ("-", 64) => Constant::Float(a - b),
        ("*", 64) => Constant::Float(a * b),
        ("/", 64) => Constant::Float(a / b),
        ("==", _) => Constant::Bool(a == b),
        ("!=", _) => Constant::Bool(a != b),
        ("<", _) => Constant::Bool(a < b),
        ("<=", _) => Constant::Bool(a <= b),
        (">", _) => Constant::Bool(a > b),
        (">=", _) => Constant::Bool(a >= b),
        _ => return None,
    })
}
