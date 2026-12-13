use super::{Checker, Constant, Evaluation, Expr, Kind, Node, Result, Span, Type, Value, invalid};
use crate::flow::FALSE;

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
        let effect = match self.hint_symbol(callee) {
            Some(Value::Print) => "debug.print".to_owned(),
            Some(Value::Panic) => "debug.panic".to_owned(),
            Some(Value::Manifest(kind)) => match kind.as_ref() {
                Kind::Effect(name) => name.clone(),
                _ => return Ok(()),
            },
            _ => return Ok(()),
        };
        Err(invalid(
            format!("{effect} is forbidden in manifest evaluation"),
            span,
        ))
    }
}
