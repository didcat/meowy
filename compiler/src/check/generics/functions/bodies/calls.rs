use super::{Body, Capability, Checker, Diagnostic, Expr, ExprKind, Pattern, Result, Span, Type};
use crate::foundation::{Call, CallMode};
use std::sync::Arc;

impl Body<'_> {
    pub(self) fn call_input(&mut self, mut expr: &Expr, ty: &Type) -> Result<Pattern> {
        while let ExprKind::Group(value) = &expr.kind {
            expr = value;
        }
        let (atom, negative) = match &expr.kind {
            ExprKind::Unary { op, value } if op == "-" => (value.as_ref(), true),
            _ => (expr, false),
        };
        if atom.spelling().is_some_and(|name| {
            self.scopes
                .iter()
                .rev()
                .any(|scope| scope.contains_key(name))
        }) || self.checker.numeric_expression(atom).is_some()
        {
            return self.expression(expr);
        }
        self.work.spend(expr.span)?;
        match &atom.kind {
            ExprKind::Int(text) => self
                .checker
                .integer(text, negative, Some(ty), expr.span)
                .map(|v| Pattern::Scalar(v.ty)),
            ExprKind::Float(text) => {
                Checker::floating(text, Some(ty), expr.span).map(|v| Pattern::Scalar(v.ty))
            }
            ExprKind::String(parts)
                if !negative
                    && parts
                        .iter()
                        .all(|part| matches!(part, crate::ast::StringPart::Text(_))) =>
            {
                Ok(Pattern::Scalar(Type::String))
            }
            _ => self.expression(expr),
        }
    }

    pub(super) fn call(&mut self, mut callee: &Expr, args: &[Expr], span: Span) -> Result<Pattern> {
        while let ExprKind::Group(value) = &callee.kind {
            callee = value;
        }
        let Some(name) = callee.spelling() else {
            return Err(Diagnostic::unsupported("calls in generic bodies", span));
        };
        let binding = self.binding_value(callee, false)?;
        let (ty, access) = match &binding {
            Pattern::Reference(inner, false) => (inner.as_ref(), CallMode::Shared),
            Pattern::Reference(inner, true) => (inner.as_ref(), CallMode::Exclusive),
            ty => (ty, CallMode::Once),
        };
        let Pattern::Param(index) = ty else {
            return Err(Checker::error(
                "E212",
                format!("`{name}` is not callable"),
                span,
            ));
        };

        let binder = &self.binders[*index].name;
        let mut selected: Option<Arc<Call>> = None;
        for bound in &self.bounds[*index] {
            if let Capability::Call(call) = bound {
                if let Some(prior) = selected.as_ref()
                    && !call.matches(&prior.params, &prior.result)
                {
                    return Err(Checker::error(
                        "E210",
                        format!("conflicting callable signatures for `{binder}`"),
                        span,
                    ));
                }
                if selected
                    .as_ref()
                    .is_none_or(|prior| call.mode.allows(prior.mode))
                {
                    selected = Some(call.clone());
                }
            }
        }
        let call = selected
            .filter(|call| call.mode.allows(access))
            .ok_or_else(|| {
                Checker::error(
                    "E210",
                    format!("calling `{name}` requires {} on `{binder}`", access.name()),
                    span,
                )
            })?;
        if access == CallMode::Once && call.mode == CallMode::Exclusive {
            return Err(Checker::error(
                "E305",
                "a CallMut binding requires exclusive access",
                callee.span,
            ));
        }
        if args.len() != call.params.len() {
            return Err(Checker::error(
                "E212",
                format!(
                    "callback expects {} arguments, found {}",
                    call.params.len(),
                    args.len()
                ),
                span,
            ));
        }
        if call.mode == CallMode::Once {
            self.binding_value(callee, true)?;
        }
        for (arg, ty) in args.iter().zip(&call.params) {
            let actual = self.call_input(arg, ty)?;
            self.work.visit_type(ty, arg.span, false)?;
            if !Pattern::concrete(ty).accepts(&actual) {
                return Err(Checker::error(
                    "E212",
                    format!(
                        "callback argument requires {}, found {}",
                        crate::documentation::model::type_name(ty),
                        actual.describe(self.binders)
                    ),
                    arg.span,
                ));
            }
        }
        self.work.visit_type(&call.result, span, false)?;
        Ok(Pattern::concrete(&call.result))
    }
}

#[cfg(test)]
mod tests {
    use crate::check::tests::{accepts, rejects};

    #[test]
    pub(crate) fn declared_modes_control_borrowed_and_consuming_callback_calls() {
        let prefix = r#"c:@"core";<S>:<(int32)->int32>;<Read>:<c.Call<S>>;"#;
        for body in [
            "a<:F:Read><int32>:(f<&F>,x<int32>){->f(f(x))}",
            "a<:F:c.Call<S>&c.Pure><int32>:(f<&F>,x<int32>){g:f;->g(x)}",
            "a<:F:c.Call<S>><int32>:(f<F>,x<int32>){f(x);->f(x)}",
            "a<:F:c.CallMut<S>><int32>:(f<&!F>,x<int32>){f(x);->f(x)}",
            "a<:F:c.CallOnce<S>><int32>:(f<F>,x<int32>){->f(x)}",
            "a<:F:c.CallOnce<S>&Read><int32>:(f<&F>,x<int32>){->f(x)}",
            "a<:F:c.Call<(uint8)->int32>><int32>:(f<&F>){->f(255)}",
            "a<:F:c.Call<(int8)->int32>><int32>:(f<&F>){->f(-128)}",
            "a<:F:c.Call<(float32,string)->boolean>><boolean>:(f<&F>){->f(1.5,\"ok\")}",
            "a<:F:c.Call<()->int32>><int32>:(f<&F>){->f()}",
        ] {
            accepts(&format!("{prefix}{body}"));
        }
        for (body, code) in [
            ("a<:F:c.CallMut<S>><int32>:(f<&F>,x<int32>){->f(x)}", "E210"),
            ("a<:F:c.CallMut<S>><int32>:(f<F>,x<int32>){->f(x)}", "E305"),
            (
                "a<:F:c.CallOnce<S>><int32>:(f<&!F>,x<int32>){->f(x)}",
                "E210",
            ),
            (
                "a<:F:c.CallOnce<S>><int32>:(f<F>,x<int32>){f(x);->f(x)}",
                "E210",
            ),
            ("a<:F:c.Pure><int32>:(f<&F>,x<int32>){->f(x)}", "E210"),
            ("a<:F:Read><boolean>:(f<&F>,x<int32>){->f(x)}", "E207"),
            ("a<:F:Read><int32>:(f<&F>,x<uint8>){->f(x)}", "E212"),
            ("a<:F:Read><int32>:(f<&F>){->f()}", "E212"),
            ("a<:F:Read><int32>:(f<&F>){->f(1,2)}", "E212"),
            (
                "a<:F:c.Call<(uint8)->int32>><int32>:(f<&F>){->f(256)}",
                "E216",
            ),
            (
                "a<:F:Read&c.Call<()->boolean>><int32>:(f<&F>){->f(1)}",
                "E210",
            ),
        ] {
            rejects(&format!("{prefix}{body}"), code);
        }
    }
}
