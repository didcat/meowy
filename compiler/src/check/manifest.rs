mod aggregate;
mod custom;
pub(crate) mod imports;
mod policy;
mod rules;
pub(crate) mod source;
mod style;
mod tools;

use super::{Checker, Constant, Result, Value, required::Budget};
use crate::ast::{Block, Expr, ExprKind, Span, StmtKind, StringPart};
use crate::diagnostic::Diagnostic;
use crate::hir::{self, Type};
use std::collections::BTreeMap;
use std::sync::Arc;

pub(crate) type Fields = BTreeMap<String, Node>;

#[derive(Clone)]
pub(crate) struct Node {
    pub(crate) kind: Arc<Kind>,
    pub(crate) span: Span,
    pub(super) slots: usize,
    pub(super) bytes: usize,
}

pub(crate) enum Kind {
    Scalar(Constant, Option<Type>),
    Fields(Fields),
    List(Vec<Node>),
    Import(String),
    Effect(String),
    Deferred,
    Facade(Arc<Fields>),
}

impl Node {
    pub(super) fn new(kind: Kind, span: Span) -> Self {
        let mut slots = 0;
        let mut bytes = 0;
        let include = |node: &Node| {
            slots += node.slots + 1;
            bytes += node.bytes;
        };
        match &kind {
            Kind::Fields(fields) => fields.values().for_each(include),
            Kind::List(items) => items.iter().for_each(include),
            Kind::Scalar(Constant::String(text), _) => bytes = text.len(),
            _ => {}
        }
        Self {
            kind: Arc::new(kind),
            span,
            slots,
            bytes,
        }
    }

    pub(crate) fn fields(&self, path: &str) -> Result<&Fields> {
        match self.kind.as_ref() {
            Kind::Fields(fields) => Ok(fields),
            _ => Err(invalid(format!("expected a record at {path}"), self.span)),
        }
    }
}

pub(crate) fn invalid(message: impl Into<String>, span: Span) -> Diagnostic {
    Diagnostic::new("E505", message, span)
}

pub(crate) fn evaluate(block: &Block) -> Result<(Fields, imports::Imports)> {
    let mut eval = Evaluation {
        checker: Checker::new(),
        scopes: Vec::new(),
        facade: false,
        budget: Budget {
            root: block.span,
            ..Budget::default()
        },
    };
    let fields = eval.record(block)?;
    let mut imports = imports::Imports::default();
    for (name, value) in &fields {
        match name.as_str() {
            "export" => {}
            "build" => policy::build(value.fields(name)?)?,
            "test" | "lsp" => tools::validate(name, value)?,
            "gatostyle" => style::validate(value.fields(name)?, None)?,
            "import" => imports = imports::validate(value.fields(name)?)?,
            _ => unreachable!(),
        }
    }
    Ok((fields, imports))
}

pub(super) struct Evaluation {
    pub(super) checker: Checker,
    pub(super) scopes: Vec<Fields>,
    pub(super) budget: Budget,
    pub(super) facade: bool,
}

impl Evaluation {
    pub(super) fn record(&mut self, block: &Block) -> Result<Fields> {
        let root = self.scopes.is_empty();
        self.scopes.push(Fields::new());
        let mut fields = Fields::new();
        for stmt in &block.stmts {
            self.budget.charge(1, 0)?;
            let span = stmt.span;
            let (name, expr, emit) = match &stmt.kind {
                StmtKind::Bind {
                    name,
                    ty,
                    mutable: false,
                    value,
                } if self.facade || ty.is_none() => (name, value, false),
                StmtKind::Emit {
                    name: Some(name),
                    ty,
                    label: None,
                    mutable: false,
                    value,
                } if self.facade || ty.is_none() => (name, value, true),
                StmtKind::TypeAlias { .. } if self.facade => continue,
                StmtKind::Emit {
                    name: None,
                    value,
                    mutable: false,
                    label: None,
                    ..
                } if self.facade => {
                    self.value(value, true)?;
                    self.budget.charge_all(0, 0, 1)?;
                    continue;
                }
                StmtKind::Emit { name: None, .. } => {
                    return Err(invalid("configuration requires named fields", span));
                }
                StmtKind::Emit { mutable: true, .. } => {
                    return Err(invalid("configuration fields must be immutable", span));
                }
                StmtKind::Expr(expr) => {
                    self.value(expr, false)?;
                    continue;
                }
                _ => return Err(Diagnostic::unsupported("manifest statement", span)),
            };
            if self.scopes.last().unwrap().contains_key(name) {
                return Err(invalid(format!("duplicate manifest name {name:?}"), span));
            }
            if root
                && emit
                && !matches!(
                    name.as_str(),
                    "import" | "export" | "build" | "test" | "gatostyle" | "lsp"
                )
            {
                return Err(invalid(format!("unknown manifest field {name:?}"), span));
            }
            let mut value = if root && emit && name == "export" {
                self.facade = true;
                let value = self.value(expr, true)?;
                self.facade = false;
                value.fields("export")?;
                if facade_block(expr).is_none() {
                    return Err(Diagnostic::unsupported("computed manifest facade", span));
                }
                let outer = Arc::new(self.scopes[0].clone());
                Node::new(Kind::Facade(outer), span)
            } else {
                self.value(expr, true)?
            };
            value.span = span;
            if emit {
                self.budget.charge_all(0, 0, 1)?;
                fields.insert(name.clone(), value.clone());
            }
            self.scopes.last_mut().unwrap().insert(name.clone(), value);
        }
        self.scopes.pop();
        Ok(fields)
    }

    pub(super) fn lookup(&self, name: &str) -> Option<&Node> {
        self.scopes.iter().rev().find_map(|scope| scope.get(name))
    }

    pub(super) fn value(&mut self, expr: &Expr, own: bool) -> Result<Node> {
        if let ExprKind::Group(value) = &expr.kind {
            return self.value(value, own);
        }
        let number = Checker::numeric_lookup(expr, |name| self.lookup(name).is_some());
        let expr = number.as_deref().unwrap_or(expr);
        let span = expr.span;
        self.budget.charge(1, 0)?;
        let kind = match &expr.kind {
            ExprKind::Block(block) => Kind::Fields(self.record(block)?),
            ExprKind::List(values) => {
                let mut items = Vec::new();
                for value in values {
                    items.push(self.value(value, true)?);
                    self.budget.charge_all(0, 0, 1)?;
                }
                Kind::List(items)
            }
            ExprKind::Index { value, index } => {
                let collection = self.value(value, false)?;
                let position = self.value(index, false)?;
                let items = collection.list("indexed manifest value")?;
                let n = match position.kind.as_ref() {
                    Kind::Scalar(Constant::Int(n), _) => *n,
                    Kind::Scalar(Constant::String(_), _) => {
                        return Err(Diagnostic::unsupported(
                            "named-list alias lookup",
                            index.span,
                        ));
                    }
                    _ => {
                        return Err(Checker::error(
                            "E222",
                            "list positions require an integer",
                            index.span,
                        ));
                    }
                };
                let offset = Checker::list_offset(n, Some(items.len()), items.len(), index.span)?;
                return self.read(items[offset].clone(), own, span);
            }
            ExprKind::String(parts) => {
                let [StringPart::Text(text)] = parts.as_slice() else {
                    return Err(Diagnostic::unsupported("manifest interpolation", span));
                };
                self.budget.materialize(0, 0, 0, text.len())?;
                Kind::Scalar(Constant::String(text.clone()), None)
            }
            ExprKind::Float(text) => {
                let value = Checker::floating(text, None, span)?;
                let hir::ExprKind::Float(n) = value.kind else {
                    unreachable!()
                };
                Kind::Scalar(Constant::Float(n), None)
            }
            ExprKind::Unary { op, value } if op == "-" => {
                match self.value(value, false)?.kind.as_ref() {
                    Kind::Scalar(Constant::Int(n), None) => Kind::Scalar(Constant::Int(-n), None),
                    Kind::Scalar(Constant::Float(n), None) => {
                        Kind::Scalar(Constant::Float(-n), None)
                    }
                    _ => return Err(invalid("expected a number for negation", span)),
                }
            }
            ExprKind::Int(text) => {
                let ty = Type::Int {
                    bits: 64,
                    signed: false,
                };
                let value = self
                    .checker
                    .integer(text, false, Some(&ty), span)
                    .map_err(|_| invalid("invalid manifest integer", span))?;
                let hir::ExprKind::Int(n) = value.kind else {
                    unreachable!()
                };
                Kind::Scalar(Constant::Int(n), None)
            }
            ExprKind::Name(name) => {
                if let Some(node) = self.lookup(name).cloned() {
                    return self.read(node, own, span);
                }
                let Value::Constant(value) = self.checker.value(name, span)? else {
                    return Err(Diagnostic::unsupported("manifest binding", span));
                };
                Kind::Scalar(value, None)
            }
            ExprKind::TypeValue(_) | ExprKind::Function { .. } if self.facade => Kind::Deferred,
            ExprKind::Import(name)
                if self.facade
                    || matches!(
                        name.as_str(),
                        "debug"
                            | "io"
                            | "fs"
                            | "env"
                            | "process"
                            | "net"
                            | "tls"
                            | "time"
                            | "random"
                    ) =>
            {
                Kind::Import(name.clone())
            }
            ExprKind::Field { value, name } => {
                let base = self.value(value, false)?;
                if let Kind::Import(module) = base.kind.as_ref() {
                    if !matches!(
                        (module.as_str(), name.as_str()),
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
                return self.read(field.clone(), own, span);
            }
            ExprKind::Call { callee, .. } => {
                if let Kind::Effect(name) = self.value(callee, false)?.kind.as_ref() {
                    return Err(invalid(
                        format!("{name} is forbidden in manifest evaluation"),
                        span,
                    ));
                }
                return Err(Diagnostic::unsupported("manifest helper call", span));
            }
            _ => return Err(Diagnostic::unsupported("manifest expression", span)),
        };
        Ok(Node::new(kind, span))
    }

    pub(super) fn read(&mut self, mut value: Node, own: bool, span: Span) -> Result<Node> {
        if own {
            self.budget.materialize(0, 0, value.slots, value.bytes)?;
        }
        value.span = span;
        Ok(value)
    }
}

pub(crate) fn scope(outer: &Fields) -> super::Scope {
    let values = outer
        .iter()
        .map(|(name, input)| (name.clone(), Value::Manifest(input.kind.clone())))
        .collect();
    super::Scope {
        values,
        ..super::Scope::default()
    }
}

pub(super) fn symbol(kind: &Arc<Kind>, span: Span) -> Result<Value> {
    match kind.as_ref() {
        Kind::Scalar(value, Some(ty)) => Ok(Value::Static {
            value: value.clone(),
            ty: ty.clone(),
        }),
        Kind::Scalar(Constant::Int(n), None) => {
            if i32::try_from(*n).is_err() {
                return Err(Checker::error(
                    "E216",
                    format!("manifest integer {n} does not fit int32"),
                    span,
                ));
            }
            Ok(Value::Static {
                value: Constant::Int(*n),
                ty: Type::Int {
                    bits: 32,
                    signed: true,
                },
            })
        }
        Kind::Scalar(value, None) => Ok(Value::Constant(value.clone())),
        Kind::Fields(_) | Kind::List(_) => Ok(Value::Manifest(kind.clone())),
        Kind::Import(name) => crate::foundation::Module::resolve(name)
            .map(Value::Module)
            .ok_or_else(|| Diagnostic::unsupported("manifest module identity", span)),
        Kind::Effect(name) if name == "debug.print" => Ok(Value::Print),
        Kind::Effect(name) if name == "debug.panic" => Ok(Value::Panic),
        _ => Err(Diagnostic::unsupported(
            "manifest identity in an export",
            span,
        )),
    }
}

pub(crate) fn facade_block(mut expr: &Expr) -> Option<&Block> {
    while let ExprKind::Group(value) = &expr.kind {
        expr = value;
    }
    if let ExprKind::Block(block) = &expr.kind {
        return Some(block);
    }
    None
}

#[cfg(test)]
mod tests;
