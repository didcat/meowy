mod aggregate;
mod custom;
mod execute;
mod helpers;
pub(crate) mod imports;
mod inputs;
mod lazy;
mod lists;
mod members;
mod policy;
mod rules;
mod scalars;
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mode {
    Runtime,
    Facade,
    Required,
}

impl Checker {
    pub(super) fn checking_manifest(&self) -> bool {
        match self.manifest_mode {
            Mode::Runtime => false,
            Mode::Facade => self.owner == 0,
            Mode::Required => true,
        }
    }
}

#[derive(Clone)]
pub(crate) struct Node {
    pub(crate) kind: Arc<Kind>,
    pub(crate) span: Span,
    pub(super) slots: usize,
    pub(super) depth: usize,
    pub(super) bytes: usize,
    pub(super) mutable: bool,
}

pub(crate) struct List {
    pub(super) items: Vec<Node>,
    pub(super) ty: Option<Type>,
}

pub(crate) struct Facade {
    pub(crate) outer: Fields,
    pub(crate) calls: BTreeMap<(usize, usize), Node>,
}

pub(crate) enum Kind {
    Scalar(Constant, Option<Type>),
    Fields(Fields),
    Scratch(Fields),
    List(List),
    Import(String),
    Effect(String),
    Helper(hir::FunctionId),
    Deferred,
    Facade(Arc<Facade>),
}

impl Node {
    pub(super) fn new(kind: Kind, span: Span) -> Self {
        let mut slots = 0;
        let mut depth = usize::from(matches!(
            kind,
            Kind::Fields(_) | Kind::List(_) | Kind::Scratch(_)
        ));
        let mut bytes = 0;
        let mut mutable = matches!(kind, Kind::Scratch(_));
        let include = |node: &Node| {
            slots += node.slots + 1;
            depth = depth.max(node.depth + 1);
            bytes += node.bytes;
            mutable |= node.mutable;
        };
        match &kind {
            Kind::Fields(fields) | Kind::Scratch(fields) => fields.values().for_each(include),
            Kind::List(list) => list.items.iter().for_each(include),
            Kind::Scalar(Constant::String(text), _) => bytes = text.len(),
            _ => {}
        }
        Self {
            kind: Arc::new(kind),
            span,
            slots,
            depth,
            bytes,
            mutable,
        }
    }

    pub(crate) fn fields(&self, path: &str) -> Result<&Fields> {
        match self.kind.as_ref() {
            Kind::Fields(fields) | Kind::Scratch(fields) => Ok(fields),
            _ => Err(invalid(format!("expected a record at {path}"), self.span)),
        }
    }
}

pub(crate) fn invalid(message: impl Into<String>, span: Span) -> Diagnostic {
    Diagnostic::new("E505", message, span)
}

pub(crate) fn evaluate(block: &Block) -> Result<(Fields, imports::Imports)> {
    let mut eval = Evaluation::new(block.span);
    let fields = eval.record(block)?;
    eval.checker.check_purity()?;
    let mut imports = imports::Imports::default();
    for (name, value) in &fields {
        match name.as_str() {
            "export" => {
                if !matches!(value.kind.as_ref(), Kind::Facade(_)) {
                    return Err(invalid("expected an export facade", value.span));
                }
            }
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
    pub(super) aliases: Vec<BTreeMap<String, Option<Type>>>,
    pub(super) budget: Budget,
    pub(super) facade: bool,
    pub(super) calls: BTreeMap<(usize, usize), Node>,
}

impl Evaluation {
    pub(super) fn new(root: Span) -> Self {
        Self {
            checker: Checker::new(),
            scopes: Vec::new(),
            aliases: Vec::new(),
            budget: Budget {
                root,
                ..Budget::default()
            },
            facade: false,
            calls: BTreeMap::new(),
        }
    }

    pub(super) fn record(&mut self, block: &Block) -> Result<Fields> {
        self.record_input(block, None)
    }

    pub(self) fn record_input(
        &mut self,
        block: &Block,
        expected: Option<&[hir::Field]>,
    ) -> Result<Fields> {
        let root = self.scopes.is_empty();
        let facade = self.facade;
        let depth = self.checker.scopes.len();
        self.scopes.push(Fields::new());
        self.aliases.push(BTreeMap::new());
        self.checker.scopes.push(super::Scope::default());
        let result = self.fields(block, root, expected);
        self.checker.scopes.truncate(depth);
        self.scopes.pop();
        self.aliases.pop();
        self.facade = facade;
        result
    }

    pub(self) fn fields(
        &mut self,
        block: &Block,
        root: bool,
        expected: Option<&[hir::Field]>,
    ) -> Result<Fields> {
        let mut fields = Fields::new();
        for stmt in &block.stmts {
            self.budget.charge(1, 0)?;
            let span = stmt.span;
            let (name, expr, annotation, emit) = match &stmt.kind {
                StmtKind::Bind {
                    name,
                    ty,
                    mutable: false,
                    value,
                } => (name, value, ty.as_ref(), false),
                StmtKind::Emit {
                    name: Some(name),
                    ty,
                    label: None,
                    mutable: false,
                    value,
                } => (name, value, ty.as_ref(), true),
                StmtKind::TypeAlias {
                    name, params, ty, ..
                } if self.facade => {
                    let resolved = if params.is_empty() {
                        self.facade_type(ty)
                    } else {
                        None
                    };
                    self.aliases
                        .last_mut()
                        .unwrap()
                        .insert(name.clone(), resolved);
                    continue;
                }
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
            if !self.facade
                && !emit
                && let ExprKind::Function { params, body } = &expr.kind
            {
                let input = self.helper(name, annotation, params, body, span)?;
                self.scopes.last_mut().unwrap().insert(name.clone(), input);
                continue;
            }
            let slot = if emit && let Some(fields) = expected {
                Some(inputs::field_type(fields, name, span)?)
            } else {
                None
            };
            let mut value = if let Some(ty) = annotation.filter(|_| !self.facade) {
                let ty = self.annotation(ty)?;
                let value = self.typed(expr, &ty)?;
                if let Some(expected) = slot {
                    value.check_type(expected)?;
                }
                value
            } else if let Some(ty) = annotation.and_then(|input| self.facade_type(input))
                && !matches!(expr.kind, ExprKind::Function { .. })
            {
                self.budget.charge(1, 1)?;
                let input = self.operand(expr, true, Some(&ty))?;
                if matches!(input.kind.as_ref(), Kind::Scalar(..)) {
                    self.fold(Checker::expected_value(input.scalar()?, &ty, expr.span)?)?
                } else {
                    input
                }
            } else if let Some(expected) = slot {
                self.typed(expr, expected)?
            } else if root && emit && name == "export" {
                self.facade = true;
                let value = self.value(expr, true)?;
                self.facade = false;
                value.fields("export")?;
                if facade_block(expr).is_none() {
                    return Err(Diagnostic::unsupported("computed manifest facade", span));
                }
                let facade = Facade {
                    outer: self.scopes[0].clone(),
                    calls: std::mem::take(&mut self.calls),
                };
                Node::new(Kind::Facade(Arc::new(facade)), span)
            } else {
                self.value(expr, true)?
            };
            value.span = span;
            if emit {
                if (root || self.facade) && value.mutable {
                    return Err(invalid(
                        "mutable state cannot escape manifest evaluation",
                        span,
                    ));
                }
                self.budget.charge_all(0, 0, 1)?;
                fields.insert(name.clone(), value.clone());
            }
            let binding = match value.kind.as_ref() {
                Kind::Helper(id) => self.helper_binding(*id),
                _ => Value::Manifest(value.kind.clone()),
            };
            self.checker.declare(name, binding, span)?;
            self.scopes.last_mut().unwrap().insert(name.clone(), value);
        }
        if let Some(expected) = expected
            && let Some(missing) = expected
                .iter()
                .find(|field| !fields.contains_key(&field.name))
        {
            return Err(Checker::error(
                "E204",
                format!("required result field `{}` is uninitialized", missing.name),
                block.span,
            ));
        }
        Ok(fields)
    }

    pub(super) fn lookup(&self, name: &str) -> Option<&Node> {
        self.scopes.iter().rev().find_map(|scope| scope.get(name))
    }

    pub(super) fn value(&mut self, expr: &Expr, own: bool) -> Result<Node> {
        self.operand(expr, own, None)
    }

    pub(super) fn operand(
        &mut self,
        expr: &Expr,
        own: bool,
        expected: Option<&Type>,
    ) -> Result<Node> {
        if let ExprKind::Group(value) = &expr.kind {
            return self.operand(value, own, expected);
        }
        let number = Checker::numeric_lookup(expr, |name| self.lookup(name).is_some());
        let expr = number.as_deref().unwrap_or(expr);
        let span = expr.span;
        self.budget.charge(1, 0)?;
        let kind = match &expr.kind {
            ExprKind::Block(block) => {
                let shape = match expected {
                    Some(Type::Record { fields, .. }) => Some(fields.as_slice()),
                    _ => None,
                };
                Kind::Fields(self.record_input(block, shape)?)
            }
            ExprKind::List(values) => self.list_value(values, expected, span)?,
            ExprKind::Index { value, index } => {
                let collection = self.value(value, false)?;
                let position = self.value(index, false)?;
                if self.facade
                    && (matches!(collection.kind.as_ref(), Kind::Deferred)
                        || matches!(position.kind.as_ref(), Kind::Deferred))
                {
                    return Ok(Node::new(Kind::Deferred, span));
                }
                return self.element(&collection, &position, own, span);
            }
            ExprKind::String(parts) => {
                let [StringPart::Text(text)] = parts.as_slice() else {
                    return Err(Diagnostic::unsupported("manifest interpolation", span));
                };
                self.budget.materialize(0, 0, 0, text.len())?;
                Kind::Scalar(Constant::String(text.clone()), None)
            }
            ExprKind::Float(text) => {
                let value = Checker::floating(text, expected, span)?;
                return self.fold(value);
            }
            ExprKind::Unary { op, value } if op == "-" => {
                return self.negate(value, expected, span);
            }
            ExprKind::Unary { op, value } if op == "!" => {
                let node = self.value(value, false)?;
                if self.facade && matches!(node.kind.as_ref(), Kind::Deferred) {
                    return Ok(Node::new(Kind::Deferred, span));
                }
                let result = self.checker.unary_value(op, node.scalar()?, span)?;
                return self.fold(result);
            }
            ExprKind::Binary { op, left, right } if matches!(op.as_str(), "&&" | "||") => {
                return self.boolean(op, left, right, span);
            }
            ExprKind::Binary { op, left, right } => {
                return self.binary(op, left, right, expected, span);
            }
            ExprKind::Int(text) if expected.is_some() => {
                return self.fold(self.checker.integer(text, false, expected, span)?);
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
            ExprKind::Import(name) if self.facade || effect_module(name) => {
                Kind::Import(name.clone())
            }
            ExprKind::Field { value, name } => {
                let base = self.value(value, false)?;
                return self.member(&base, name, own, span);
            }
            ExprKind::Call { callee, args } => return self.call(callee, args, span),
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

pub(super) fn effect_module(name: &str) -> bool {
    matches!(
        name,
        "debug" | "io" | "fs" | "env" | "process" | "net" | "tls" | "time" | "random"
    )
}

pub(super) fn effect_member(kind: &Kind, name: &str) -> Option<Value> {
    if let Kind::Import(module) = kind
        && members::effect(module, name)
    {
        return Some(Value::Manifest(Arc::new(Kind::Effect(format!(
            "{module}.{name}"
        )))));
    }
    None
}

pub(super) fn symbol(kind: &Arc<Kind>, span: Span, checking: bool) -> Result<Value> {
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
        Kind::Scratch(_) => Err(invalid("cannot capture mutable manifest state", span)),
        Kind::Import(name) if checking && effect_module(name) && name != "debug" => {
            Ok(Value::Manifest(kind.clone()))
        }
        Kind::Import(name) => crate::foundation::Module::resolve(name)
            .map(Value::Module)
            .ok_or_else(|| Diagnostic::unsupported("manifest module identity", span)),
        Kind::Effect(name) if name == "debug.print" => Ok(Value::Print),
        Kind::Effect(name) if name == "debug.panic" => Ok(Value::Panic),
        Kind::Effect(_) if checking => Ok(Value::Manifest(kind.clone())),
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
