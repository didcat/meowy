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
    pub(self) fn leaf(&mut self, kind: &Arc<Kind>, span: Span) -> Expr {
        let name = format!("\0manifest{}", self.scope.values.len());
        self.scope
            .values
            .insert(name.clone(), Value::Manifest(kind.clone()));
        Expr {
            kind: ExprKind::Name(name),
            span,
        }
    }

    pub(self) fn build(
        &mut self,
        kind: &Arc<Kind>,
        span: Span,
        depth: usize,
        flow: &mut crate::flow::Flow,
    ) -> Result<Expr> {
        let (slots, levels) = match kind.as_ref() {
            Kind::Fields(fields) => (fields.len(), 1),
            Kind::List(list) if depth != 0 && list.ty.is_some() => (
                list.items.iter().map(|item| item.slots + 1).sum(),
                1 + list.items.iter().map(|item| item.depth).max().unwrap_or(0),
            ),
            Kind::List(list) => (list.items.len(), 1),
            Kind::Scalar(_, _) => return Ok(self.leaf(kind, span)),
            _ => {
                return Err(Diagnostic::unsupported(
                    "manifest identity in exported data",
                    span,
                ));
            }
        };
        self.slots += slots;
        if depth + levels > MAX_RECORD_DEPTH || self.slots > crate::list::MAX_CAPACITY {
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
            Kind::List(list) if depth != 0 && list.ty.is_some() => return Ok(self.leaf(kind, span)),
            Kind::List(list) => {
                let values = list
                    .items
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
        let expected = match kind.as_ref() {
            Kind::List(list) => list.ty.as_ref(),
            _ => None,
        };
        let result = self.raw_expression(&expr, expected);
        self.documentation = docs;
        self.scopes.truncate(depth);
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check::manifest::{Constant, List, Node};

    #[test]
    pub(super) fn nested_checked_lists_cannot_reset_the_export_slot_limit() {
        let span = Span::new(2, 8);
        let item = Node::new(Kind::Scalar(Constant::Int(1), None), span);
        let ty = hir::Type::List {
            element: Box::new(Checker::primitive("int32").unwrap()),
            capacity: 256,
        };
        for n in [255, 256] {
            let row = Node::new(
                Kind::List(List {
                    items: vec![item.clone(); n],
                    ty: Some(ty.clone()),
                }),
                span,
            );
            let grid = Arc::new(Kind::List(List {
                items: vec![row; 256],
                ty: None,
            }));
            let mut init = Initializer::default();
            let result = init.build(&grid, span, 0, &mut crate::flow::Flow::new());
            if n == 255 {
                result.unwrap();
                assert_eq!(init.slots, crate::list::MAX_CAPACITY);
            } else {
                let error = result.unwrap_err();
                assert_eq!((error.code, error.span), ("B001", span));
                assert!(error.message.contains("aggregate construction budget"));
            }
        }
    }
}
