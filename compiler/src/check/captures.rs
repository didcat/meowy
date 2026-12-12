use super::{Checker, Diagnostic, Result, Value};
use crate::ast::{Block, Expr, ExprKind, Span, Stmt, StmtKind};
use crate::hir::{self, FunctionId, LocalId, PointId, Type};

mod discover;

#[derive(Clone)]
pub(super) struct Field {
    pub(self) origin: FunctionId,
    pub(self) source: LocalId,
    pub(self) name: String,
    pub(self) ty: Type,
    pub(self) span: Span,
}

impl Field {
    pub(self) fn slot(&self) -> String {
        format!("$capture{}.{}", self.origin, self.name)
    }

    pub(self) fn record(&self) -> String {
        format!("$environment{}", self.origin)
    }

    pub(self) fn read(&self, checker: &Checker, span: Span) -> Result<Expr> {
        let slot = self.slot();
        let kind = if checker.value(&slot, span).is_ok() {
            ExprKind::Name(slot)
        } else {
            let record = self.record();
            if checker.value(&record, span).is_err() {
                return Err(Diagnostic::unsupported(
                    "capture outside its defining scope",
                    span,
                ));
            }
            ExprKind::Field {
                value: Box::new(Expr {
                    kind: ExprKind::Name(record),
                    span,
                }),
                name: slot,
            }
        };
        Ok(Expr { kind, span })
    }
}

impl Checker {
    pub(super) fn capture_snapshot(
        &mut self,
        id: FunctionId,
        span: Span,
    ) -> Result<Vec<hir::Stmt>> {
        let fields = &self.environments[&id];
        let name = format!("$environment{id}");
        let stmts = fields
            .iter()
            .map(|field| Stmt {
                span: field.span,
                kind: StmtKind::Emit {
                    label: None,
                    name: Some(field.slot()),
                    ty: None,
                    mutable: false,
                    value: Expr {
                        kind: ExprKind::Name(field.name.clone()),
                        span: field.span,
                    },
                },
            })
            .collect();
        let stmt = Stmt {
            span,
            kind: StmtKind::Bind {
                name,
                ty: None,
                mutable: false,
                value: Expr {
                    span,
                    kind: ExprKind::Block(Block {
                        label: None,
                        stmts,
                        span,
                    }),
                },
            },
        };
        let docs = self.documentation.take();
        let result = self.stmt_body(&stmt);
        self.documentation = docs;
        result
    }

    pub(super) fn environment_parameters(
        &mut self,
        id: FunctionId,
        params: &mut Vec<LocalId>,
    ) -> Result<()> {
        let Some(fields) = self.environments.get(&id).cloned() else {
            return Ok(());
        };
        for field in fields {
            let local = self.local(field.ty.clone());
            self.places.insert(local);
            let slot = field.slot();
            let value = Value::Local {
                id: local,
                ty: field.ty,
                mutable: false,
                owner: self.owner,
                constant: None,
            };
            if field.origin == id {
                if let Some(input) = self.bool_inputs.get(&field.source).cloned() {
                    self.bool_inputs.insert(local, input);
                }
                if self.derived_local(field.source) {
                    self.mark_derived(local);
                }
                self.declare(&field.name, value.clone(), field.span)?;
            }
            self.declare(&slot, value, field.span)?;
            params.push(local);
        }
        Ok(())
    }

    pub(super) fn environment_arguments(
        &mut self,
        id: FunctionId,
        span: Span,
        points: &mut Vec<PointId>,
        values: &mut Vec<hir::Expr>,
    ) -> Result<()> {
        let Some(fields) = self.environments.get(&id).cloned() else {
            return Ok(());
        };
        for field in fields {
            let expr = field.read(self, span)?;
            let (point, value) = self.expr_point(&expr, Some(&field.ty))?;
            points.push(point);
            values.push(value);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) fn seeded(source: &str) -> (Checker, Block) {
        let tree = crate::parser::parse(source).unwrap();
        let mut checker = Checker::new();
        let start = source.find("n+x").unwrap();
        checker.environments.insert(
            0,
            vec![Field {
                origin: 0,
                source: 0,
                name: "n".into(),
                ty: Type::Int {
                    bits: 32,
                    signed: true,
                },
                span: Span::new(start, start + 1),
            }],
        );
        (checker, tree)
    }

    #[test]
    pub(crate) fn seeded_environment_uses_checked_record_storage_and_extra_parameters() {
        let (mut checker, tree) = seeded("n:=2;add<int32>:(x<int32>){->n+x};n=9;y:add(3)");
        let body = checker.block(&tree, None, None).unwrap();
        let f = checker.functions[0].as_ref().unwrap();
        assert_eq!(f.params.len(), 2);
        assert_eq!(checker.parameters[&f.params[1]].position, 1);
        let hir::Stmt::Bind {
            id: snapshot,
            value,
        } = &body.stmts[1]
        else {
            panic!()
        };
        assert!(matches!(value.kind, hir::ExprKind::Block(_)));
        assert!(matches!(value.ty, Type::Record { .. }));
        let call = &checker.invocations[&0];
        assert_eq!(call.args.len(), 2);
        assert!(
            checker
                .local_reads
                .values()
                .any(|read| read.local == *snapshot && read.owner == 0)
        );
        assert!(
            checker
                .local_reads
                .values()
                .any(|read| read.local == f.params[1] && read.owner == 1)
        );
        let program = hir::Program {
            body,
            functions: vec![f.clone()],
            locals: checker.locals.clone(),
        };
        checker.entry_reports(&program, tree.span).unwrap();
        crate::backend::emit_ir(&program).unwrap();
    }

    #[test]
    pub(crate) fn seeded_environment_cannot_be_erased_as_a_pointer() {
        let (mut checker, tree) = seeded("n:2;add<int32>:(x<int32>){->n+x};p<(int32)->int32>:add");
        assert_eq!(checker.block(&tree, None, None).unwrap_err().code, "E207");
    }
}
