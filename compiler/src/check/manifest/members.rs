use super::{Checker, Constant, Diagnostic, Evaluation, Kind, Node, Result, Span, invalid};
use crate::ast::{Expr, ExprKind};

impl Evaluation {
    pub(super) fn call(&mut self, callee: &Expr, args: &[Expr], span: Span) -> Result<Node> {
        let target = if let ExprKind::Field { value, name } = &callee.kind {
            self.budget.charge(1, 0)?;
            let base = self.value(value, false)?;
            if name == "size" {
                let len = match base.kind.as_ref() {
                    Kind::List(items) => Some(items.len()),
                    Kind::Scalar(Constant::String(text), _) => Some(text.len()),
                    _ => None,
                };
                if let Some(len) = len {
                    if !args.is_empty() {
                        return Err(Checker::error("E212", "size takes no arguments", span));
                    }
                    let ty = Checker::primitive("usize").expect("target usize");
                    return Ok(Node::new(
                        Kind::Scalar(Constant::Int(len as i128), Some(ty)),
                        span,
                    ));
                }
            }
            self.member(&base, name, false, callee.span)?
        } else {
            self.value(callee, false)?
        };

        if let Kind::Effect(name) = target.kind.as_ref() {
            return Err(invalid(
                format!("{name} is forbidden in manifest evaluation"),
                span,
            ));
        }
        Err(Diagnostic::unsupported("manifest helper call", span))
    }

    pub(super) fn member(
        &mut self,
        base: &Node,
        name: &str,
        own: bool,
        span: Span,
    ) -> Result<Node> {
        if let Kind::Import(module) = base.kind.as_ref() {
            if !matches!(
                (module.as_str(), name),
                ("debug", "print" | "panic")
                    | ("env", "snapshot")
                    | (
                        "process",
                        "arguments" | "working_directory" | "run" | "spawn"
                    )
                    | (
                        "io",
                        "stdin" | "stdout" | "stderr" | "copy" | "read_exact" | "write_all"
                    )
                    | (
                        "fs",
                        "open"
                            | "open_native"
                            | "read_all"
                            | "write_all"
                            | "canonicalize"
                            | "replace"
                            | "entries"
                            | "create_directory"
                            | "remove_file"
                            | "remove_directory"
                            | "rename"
                    )
                    | ("net", "resolve" | "connect" | "listen" | "datagram")
                    | ("tls", "system_roots" | "connect" | "accept")
                    | (
                        "time",
                        "now" | "clock_info" | "sleep" | "sleep_until" | "timer" | "ticker"
                    )
                    | ("random", "secure_fill")
            ) {
                if self.facade {
                    return Ok(Node::new(Kind::Deferred, span));
                }
                return Err(Diagnostic::unsupported("manifest module member", span));
            }
            return Ok(Node::new(Kind::Effect(format!("{module}.{name}")), span));
        }
        if self.facade && matches!(base.kind.as_ref(), Kind::Deferred) {
            return Ok(Node::new(Kind::Deferred, span));
        }
        let field = base
            .fields(name)?
            .get(name)
            .ok_or_else(|| invalid(format!("unknown manifest field {name:?}"), span))?;
        self.read(field.clone(), own, span)
    }
}
