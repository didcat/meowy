use super::{
    Block, Checker, Diagnostic, Expr, ExprKind, Field, Result, Span, Stmt, StmtKind, Type, Value,
};
use crate::ast::{Param, StringPart};
use crate::{
    foundation::{Item, Module},
    hir::{FunctionId, LocalId},
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Name {
    Local,
    Module(Module),
    Literal,
}

struct Scan<'a, 'c> {
    checker: &'c mut Checker,
    scopes: Vec<BTreeMap<&'a str, Name>>,
    seen: BTreeSet<(FunctionId, LocalId)>,
    fields: Vec<Field>,
}

impl Checker {
    pub(in crate::check) fn discover_captures<'a>(
        &mut self,
        name: &'a str,
        params: &'a [Param],
        body: &'a Block,
    ) -> Result<()> {
        let mut names = BTreeMap::from([(name, Name::Local)]);
        for param in params {
            names.insert(&param.name, Name::Local);
        }
        let mut scan = Scan {
            checker: self,
            scopes: vec![names],
            seen: BTreeSet::new(),
            fields: Vec::new(),
        };
        scan.block(body, false)?;
        let fields = scan.fields;
        if !fields.is_empty() {
            self.environments.insert(self.functions.len(), fields);
        }
        Ok(())
    }
}

impl<'a> Scan<'a, '_> {
    pub(self) fn binding(&self, name: &str) -> Option<Name> {
        self.scopes
            .iter()
            .rev()
            .find_map(|scope| scope.get(name))
            .copied()
    }

    pub(self) fn symbol(&self, expr: &Expr) -> Name {
        match &expr.kind {
            ExprKind::Group(value) => self.symbol(value),
            ExprKind::Import(module) => Module::resolve(module).map_or(Name::Local, Name::Module),
            ExprKind::Field { value, name } => match self.symbol(value) {
                Name::Module(module) if module.item(name) == Some(Item::Literal) => Name::Literal,
                _ => Name::Local,
            },
            _ => {
                let Some(name) = expr.spelling() else {
                    return Name::Local;
                };
                if let Some(found) = self.binding(name) {
                    return found;
                }
                match self
                    .checker
                    .scopes
                    .iter()
                    .rev()
                    .find_map(|scope| scope.values.get(name))
                {
                    Some(Value::Module(module)) => Name::Module(*module),
                    Some(Value::Foundation(Item::Literal)) => Name::Literal,
                    _ => Name::Local,
                }
            }
        }
    }

    pub(self) fn read(&mut self, name: &'a str, span: Span, write: bool) -> Result<()> {
        if self.binding(name).is_some() {
            return Ok(());
        }
        let value = self
            .checker
            .scopes
            .iter()
            .rev()
            .find_map(|scope| scope.values.get(name));
        if let Some(Value::Function { id, .. }) = value
            && let Some(fields) = self.checker.environments.get(id)
        {
            for field in fields {
                if !self.checker.flow.spend(field.name.len() + 1) {
                    return Err(Diagnostic::unsupported(
                        "closure capture budget exhausted",
                        span,
                    ));
                }
                if self.seen.insert((field.origin, field.source)) {
                    self.fields.push(Field {
                        span,
                        ..field.clone()
                    });
                }
            }
            return Ok(());
        }
        let Some(Value::Local {
            id,
            ty,
            owner,
            mutable,
            ..
        }) = value
        else {
            return Ok(());
        };
        if *owner != self.checker.owner
            || !matches!(
                ty,
                Type::Bool | Type::Int { .. } | Type::Float { .. } | Type::String | Type::Null
            )
        {
            return Ok(());
        }
        if write && *mutable {
            return Err(Diagnostic::unsupported(
                "mutable closure environments",
                span,
            ));
        }
        let origin = self.checker.functions.len();
        if self.seen.insert((origin, *id)) {
            if !self.checker.flow.spend(name.len() + 1) {
                return Err(Diagnostic::unsupported(
                    "closure capture budget exhausted",
                    span,
                ));
            }
            self.fields.push(Field {
                origin,
                holder: origin,
                source: *id,
                name: name.to_owned(),
                ty: ty.clone(),
                span,
            });
        }
        Ok(())
    }

    pub(self) fn block(&mut self, block: &'a Block, receiver: bool) -> Result<()> {
        self.scopes.push(BTreeMap::new());
        if receiver {
            self.scopes.last_mut().unwrap().insert("$", Name::Local);
        }
        for stmt in &block.stmts {
            self.stmt(stmt)?;
        }
        self.scopes.pop();
        Ok(())
    }

    pub(self) fn stmt(&mut self, stmt: &'a Stmt) -> Result<()> {
        match &stmt.kind {
            StmtKind::Bind { name, value, .. }
            | StmtKind::Emit {
                name: Some(name),
                value,
                ..
            } => {
                self.expr(value, false)?;
                let kind = self.symbol(value);
                self.scopes.last_mut().unwrap().insert(name, kind);
            }
            StmtKind::Emit { value, .. } | StmtKind::Expr(value) => self.expr(value, false)?,
            StmtKind::Assign { target, value } => {
                self.expr(target, true)?;
                self.expr(value, false)?;
            }
            StmtKind::Match { arms } => {
                for (condition, stmt) in arms {
                    if let Some(condition) = condition {
                        self.expr(condition, false)?;
                    }
                    self.scopes.push(BTreeMap::new());
                    self.stmt(stmt)?;
                    self.scopes.pop();
                }
            }
            StmtKind::Forward { name, .. } | StmtKind::GenericFunction { name, .. } => {
                self.scopes.last_mut().unwrap().insert(name, Name::Local);
            }
            StmtKind::TypeAlias { .. } => (),
        }
        Ok(())
    }

    pub(self) fn expr(&mut self, expr: &'a Expr, write: bool) -> Result<()> {
        if !self.checker.flow.spend(1) {
            return Err(Diagnostic::unsupported(
                "closure discovery budget exhausted",
                expr.span,
            ));
        }
        match &expr.kind {
            ExprKind::Name(name) => self.read(name, expr.span, write)?,
            ExprKind::Int(value) | ExprKind::Float(value) if !value.literal => {
                let name = value
                    .split_once('.')
                    .map_or(value.as_str(), |(name, _)| name);
                self.read(
                    name,
                    Span::new(expr.span.start, expr.span.start + name.len()),
                    write,
                )?;
            }
            ExprKind::String(parts) => {
                for part in parts {
                    if let StringPart::Value(value) = part {
                        self.expr(value, false)?;
                    }
                }
            }
            ExprKind::Unary { op, value } => self.expr(value, op == "&!")?,
            ExprKind::Group(value)
            | ExprKind::Field { value, .. }
            | ExprKind::Ascribe { value, .. }
            | ExprKind::Specialize { value, .. } => self.expr(value, write)?,
            ExprKind::Binary { left, right, .. } => {
                self.expr(left, false)?;
                self.expr(right, false)?;
            }
            ExprKind::Index { value, index } => {
                self.expr(value, write)?;
                self.expr(index, false)?;
            }
            ExprKind::Block(block) => self.block(block, false)?,
            ExprKind::Call { callee, args } | ExprKind::Dispatch { callee, args, .. } => {
                if let ExprKind::Dispatch { value, .. } = &expr.kind {
                    self.expr(value, false)?;
                }
                self.expr(callee, false)?;
                if self.symbol(callee) != Name::Literal {
                    for arg in args {
                        self.expr(arg, false)?;
                    }
                }
            }
            ExprKind::DispatchBlock { value, block } => {
                self.expr(value, false)?;
                self.block(block, true)?;
            }
            ExprKind::List(values) => {
                for value in values {
                    self.expr(value, false)?;
                }
            }
            ExprKind::TypeQuery(_)
            | ExprKind::TypeValue(_)
            | ExprKind::Label(_)
            | ExprKind::Import(_)
            | ExprKind::Function { .. }
            | ExprKind::Int(_)
            | ExprKind::Float(_)
            | ExprKind::Unsupported(_) => (),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    pub(crate) fn nested_snapshots_keep_original_slots_and_update_their_holders() {
        let source = r#"
n := 1
a : (x <int32>) { -> n + x }
alias : a
n = 2
b : (x <int32>) { -> a(x) + alias(x) + n }
n = 3
c : (x <int32>) { -> b(x) + a(x) + n }
value : c(4)
"#;
        let mut checker = Checker::new();
        checker
            .block(&crate::parser::parse(source).unwrap(), None, None)
            .unwrap();
        for id in 0..3 {
            let fields = &checker.environments[&id];
            assert_eq!(fields.len(), id + 1);
            assert!(
                fields
                    .iter()
                    .all(|field| field.holder == id && field.source == 0)
            );
            assert!(fields.iter().map(|field| field.origin).eq(0..=id));
            assert_eq!(checker.functions[id].as_ref().unwrap().params.len(), id + 2);
        }
        crate::compile(source).unwrap();
    }

    #[test]
    pub(crate) fn nested_capture_checks_preserve_shadowing_and_purity_boundaries() {
        let outer = "offset:=3;add:(x<int32>){->x+offset};offset=10;";
        crate::compile(&format!(
            "{outer}g:(x<int32>){{add:(x<int32>){{->x-1}};->add(x)}};ptr<(int32)->int32>:g"
        ))
        .unwrap();
        let source = format!("{outer}g:(x<int32>){{->add(x)}};ptr<(int32)->int32>:g");
        assert_eq!(crate::compile(&source).unwrap_err()[0].code, "E207");
        let source = r#"
c : @"core"
apply <:F : c.Call<(int32) -> int32> & c.Pure><int32> : (f <&F>, n <int32>) { -> f(n) }
offset := 3
noisy : (x <int32>) { @"debug".print(offset); -> x }
wrap : (x <int32>) { -> noisy(x) }
apply(&wrap, 4)
"#;
        let error = crate::compile(source).unwrap_err().remove(0);
        assert_eq!(error.code, "E210");
        assert!(error.message.contains("noisy"));
        assert_eq!(&source[error.span.start..error.span.end], "&wrap");
    }

    #[test]
    pub(crate) fn snapshots_deduplicate_first_uses_and_skip_lexical_shadows() {
        let source = r#"
outer : true
flag : false
hidden : false
param : false
true : false
f : (param <boolean>) {
    hidden : false
    c : @"core"
    literal : c.literal
    -> flag || outer || flag || param || hidden || literal(true)
}
"#;
        let mut checker = Checker::new();
        checker
            .block(&crate::parser::parse(source).unwrap(), None, None)
            .unwrap();
        let fields = &checker.environments[&0];
        assert_eq!(fields.len(), 2);
        assert_eq!(fields[0].name, "flag");
        assert_eq!(fields[1].name, "outer");
        assert_eq!(fields[0].span.start, source.find("flag ||").unwrap());
        assert_eq!(checker.functions[0].as_ref().unwrap().params.len(), 3);
    }
}
