use super::{Checker, Kind, Result, Span, Value};
use crate::ast::{Block, Expr, ExprKind, Stmt, StmtKind};
use crate::check::{Scope, inputs::MAX_RECORD_DEPTH};
use crate::diagnostic::Diagnostic;
use crate::hir;
use std::sync::Arc;

#[derive(Default)]
struct Initializer {
    scope: Scope,
    slots: usize,
}

impl Initializer {
    pub(self) fn build(
        &mut self,
        kind: &Arc<Kind>,
        span: Span,
        depth: usize,
        flow: &mut crate::flow::Flow,
    ) -> Result<Expr> {
        let slots = match kind.as_ref() {
            Kind::Fields(fields) => fields.len(),
            Kind::List(items) => items.len(),
            Kind::Scalar(_, _) => {
                let name = format!("\0manifest{}", self.scope.values.len());
                self.scope
                    .values
                    .insert(name.clone(), Value::Manifest(kind.clone()));
                return Ok(Expr {
                    kind: ExprKind::Name(name),
                    span,
                });
            }
            _ => {
                return Err(Diagnostic::unsupported(
                    "manifest identity in exported data",
                    span,
                ));
            }
        };
        self.slots += slots;
        if depth >= MAX_RECORD_DEPTH || self.slots > crate::list::MAX_CAPACITY {
            return Err(Diagnostic::unsupported(
                "manifest aggregate construction budget",
                span,
            ));
        }

        let kind = match kind.as_ref() {
            Kind::Fields(fields) => {
                let mut stmts = Vec::with_capacity(fields.len());
                for (name, node) in fields {
                    if !flow.spend(name.len() + 1) {
                        return Err(Diagnostic::unsupported("manifest field name budget", span));
                    }
                    let value = self.build(&node.kind, span, depth + 1, flow)?;
                    stmts.push(Stmt {
                        kind: StmtKind::Emit {
                            label: None,
                            name: Some(name.clone()),
                            ty: None,
                            mutable: false,
                            value,
                        },
                        span,
                    });
                }
                ExprKind::Block(Block {
                    label: None,
                    stmts,
                    span,
                })
            }
            Kind::List(items) => {
                let values = items
                    .iter()
                    .map(|node| self.build(&node.kind, span, depth + 1, flow))
                    .collect::<Result<_>>()?;
                ExprKind::List(values)
            }
            _ => unreachable!(),
        };
        Ok(Expr { kind, span })
    }
}

impl Checker {
    pub(in crate::check) fn manifest_data(
        &mut self,
        kind: &Arc<Kind>,
        span: Span,
    ) -> Result<hir::Expr> {
        let mut initializer = Initializer::default();
        let expr = initializer.build(kind, span, 0, &mut self.flow)?;
        let depth = self.scopes.len();
        self.scopes.push(initializer.scope);
        let docs = self.documentation.take();
        let result = self.raw_expression(&expr, None);
        self.documentation = docs;
        self.scopes.truncate(depth);
        result
    }
}
