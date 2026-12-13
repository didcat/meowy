use super::{Checker, Constant, Result, Spec, Value};
use crate::ast::{self, ExprKind, Span, TypeKind};
use crate::diagnostic::Diagnostic;
use crate::foundation::{Call, CallMode, Capability, Descriptor, Item, Module};
use crate::hir::{self, Type};
use std::collections::BTreeMap;

impl Checker {
    pub(crate) fn primitive(name: &str) -> Option<Type> {
        Some(match name {
            "null" => Type::Null,
            "never" => Type::Never,
            "boolean" => Type::Bool,
            "string" => Type::String,
            "isize" => Type::Int {
                bits: 64,
                signed: true,
            },
            "usize" => Type::Int {
                bits: 64,
                signed: false,
            },
            "float32" => Type::Float { bits: 32 },
            "float64" => Type::Float { bits: 64 },
            value => {
                let (digits, signed) = if let Some(digits) = value.strip_prefix("uint") {
                    (digits, false)
                } else {
                    let digits = value.strip_prefix("int")?;
                    (digits, true)
                };
                let bits = digits.parse().ok()?;
                if ![8, 16, 32, 64].contains(&bits) {
                    return None;
                }
                Type::Int { bits, signed }
            }
        })
    }

    pub(crate) fn value(&self, name: &str, span: Span) -> Result<Value> {
        let value = self
            .scopes
            .iter()
            .rev()
            .find_map(|scope| scope.values.get(name))
            .cloned()
            .ok_or_else(|| Self::error("E201", format!("unknown value `{name}`"), span))?;
        match &value {
            Value::Manifest(kind) => super::manifest::symbol(kind, span, self.checking_manifest()),
            Value::Pending(id) if self.queries[*id].owner != self.owner => Err(Self::error(
                "E223",
                "proof descriptors cannot be captured by another function",
                span,
            )),
            Value::Local { .. } if self.required => Ok(value),
            Value::Local { owner, .. } | Value::Control { owner, .. } if *owner != self.owner => {
                Err(Diagnostic::unsupported(
                    "capturing a value from an enclosing function or module",
                    span,
                ))
            }
            _ => Ok(value),
        }
    }

    pub(crate) fn declare(&mut self, name: &str, value: Value, span: Span) -> Result<()> {
        let scope = self.scopes.last_mut().expect("scope");
        if scope.values.contains_key(name) {
            return Err(Self::error(
                "E203",
                format!("value `{name}` is already declared in this scope"),
                span,
            ));
        }
        scope.values.insert(name.into(), value);
        if self.documentation.is_some() {
            scope.doc_values.insert(name.into(), span.start);
        }
        Ok(())
    }

    pub(crate) fn local(&mut self, ty: Type) -> usize {
        let id = self.locals.len();
        if ty.has_mutable_fields() {
            self.proofs.fields.insert(id);
        }
        self.locals.push(ty);
        self.proofs.bindings.insert(id, self.reach);
        id
    }

    pub(crate) fn spec(&mut self, expr: &ast::TypeExpr) -> Result<Spec> {
        self.source_spec(expr, false)
    }

    pub(crate) fn source_spec(&mut self, expr: &ast::TypeExpr, charge: bool) -> Result<Spec> {
        if charge
            && matches!(
                expr.kind,
                TypeKind::Function { .. }
                    | TypeKind::Apply { .. }
                    | TypeKind::Record { .. }
                    | TypeKind::Union(_)
                    | TypeKind::List { .. }
                    | TypeKind::Reference { .. }
            )
        {
            self.type_work.as_mut().unwrap().logical.charge(1, 1)?;
        }
        let spec = self.source_spec_inner(expr, charge)?;
        if charge && matches!(expr.kind, TypeKind::Name(_) | TypeKind::Computed(_)) {
            self.type_work.as_mut().unwrap().logical_spec(&spec)?;
        }
        Ok(spec)
    }

    pub(crate) fn source_type(&mut self, expr: &ast::TypeExpr, charge: bool) -> Result<Type> {
        let spec = self.source_spec(expr, charge)?;
        self.spec_type(spec, expr.span)
    }

    pub(super) fn named_spec(&mut self, name: &str, span: Span) -> Result<Spec> {
        if let Some(spec) = self
            .scopes
            .iter()
            .rev()
            .find_map(|scope| scope.types.get(name))
        {
            return Ok(spec.clone());
        }
        if let Some((module, member)) = name.split_once('.') {
            match self.value(module, span)? {
                Value::FileModule { id, .. } => return self.module_type(id, member, span),
                Value::Module(module) => {
                    if let Some(capability) = Capability::resolve(module, member) {
                        return Ok(Spec::Capability(capability));
                    }
                    if module == Module::Core {
                        if CallMode::resolve(module, member).is_some() {
                            return Err(Self::error(
                                "E212",
                                "a callable capability requires one signature",
                                span,
                            ));
                        }
                        if member == "Type" {
                            return Ok(Spec::Meta);
                        }
                        return Self::primitive(member).map(Spec::Data).ok_or_else(|| {
                            if ["int128", "uint128", "error", "any"].contains(&member) {
                                Diagnostic::unsupported(format!("type `core.{member}`"), span)
                            } else {
                                Self::error("E202", format!("unknown core type `{member}`"), span)
                            }
                        });
                    }
                    if let Some(ty) = Descriptor::resolve(module, member) {
                        return Ok(Spec::Descriptor(ty));
                    }
                    if let Some(Item::Type(ty)) = module.item(member) {
                        return Ok(Spec::Data(Type::Foundation(ty)));
                    }
                    if module.partial() {
                        return Err(Diagnostic::unsupported(
                            format!("type member `{}.{member}`", module.name()),
                            span,
                        ));
                    }
                }
                _ => (),
            }
            return Err(Self::error("E202", format!("unknown type `{name}`"), span));
        }

        if ["int128", "uint128", "Type", "error", "any"].contains(&name) {
            return Err(Diagnostic::unsupported(format!("type `{name}`"), span));
        }
        Err(Self::error("E202", format!("unknown type `{name}`"), span))
    }

    pub(in crate::check) fn call_mode(&self, name: &str, span: Span) -> Option<CallMode> {
        let (base, member) = name.split_once('.')?;
        let Value::Module(module) = self.value(base, span).ok()? else {
            return None;
        };
        CallMode::resolve(module, member)
    }

    pub(crate) fn source_spec_inner(&mut self, expr: &ast::TypeExpr, charge: bool) -> Result<Spec> {
        match &expr.kind {
            TypeKind::Apply { name, args } => {
                let Some(mode) = self.call_mode(name, expr.span) else {
                    return self.apply_alias(name, args, expr.span, charge);
                };
                let [arg] = args.as_slice() else {
                    return Err(Self::error(
                        "E212",
                        format!("{} requires one signature", mode.name()),
                        expr.span,
                    ));
                };
                let Spec::Function { params, result } = self.source_spec(arg, charge)? else {
                    return Err(Self::error(
                        "E212",
                        format!("{} requires a function signature", mode.name()),
                        arg.span,
                    ));
                };
                Ok(Spec::Capability(Capability::Call(std::sync::Arc::new(
                    Call {
                        mode,
                        params,
                        result,
                    },
                ))))
            }
            TypeKind::Name(name) => {
                let spec = self.named_spec(name, expr.span)?;
                if let Spec::Generic(alias) = &spec {
                    alias.arity(name, 0, expr.span)?;
                }
                Ok(spec)
            }
            TypeKind::Function { params, result } => {
                let params = params
                    .iter()
                    .map(|ty| self.source_function(ty, charge))
                    .collect::<Result<Vec<_>>>()?;
                let result = self.source_function(result, charge)?;
                Ok(Spec::Function { params, result })
            }
            TypeKind::Record { primary, fields } => {
                if charge && primary.is_none() {
                    self.type_work.as_mut().unwrap().logical.charge(1, 1)?;
                }
                let primary = primary
                    .as_ref()
                    .map(|ty| self.source_type(ty, charge))
                    .transpose()?
                    .unwrap_or(Type::Null);
                let mut result = BTreeMap::new();
                for (name, ty, mutable) in fields {
                    let ty = self.source_type(ty, charge)?;
                    if *mutable && ty.has_reference() && !ty.fixed_borrowed_value() {
                        return Err(Diagnostic::unsupported(
                            "mutable reference-bearing record fields",
                            expr.span,
                        ));
                    }
                    if result
                        .insert(
                            name.clone(),
                            hir::Field {
                                name: name.clone(),
                                ty,
                                mutable: *mutable,
                            },
                        )
                        .is_some()
                    {
                        return Err(Self::error(
                            "E206",
                            format!("duplicate record field `{name}`"),
                            expr.span,
                        ));
                    }
                }
                if matches!(primary, Type::Record { .. }) {
                    return Err(Diagnostic::unsupported(
                        "composed primary record types",
                        expr.span,
                    ));
                }
                let ty = Type::Record {
                    primary: Box::new(primary),
                    fields: result.into_values().collect(),
                };
                Ok(Spec::Data(ty))
            }
            TypeKind::Computed(value) => {
                if self.type_work.as_ref().is_some_and(|work| work.hint) {
                    return Err(Diagnostic::unsupported("computed type hint", expr.span));
                }
                if self.pending_type(value)? {
                    return Ok(Spec::Descriptor(Descriptor::Result));
                }
                Ok(Spec::Data(self.type_value(value)?))
            }
            TypeKind::Union(types) => {
                let types = types
                    .iter()
                    .map(|ty| {
                        let spec = self.source_spec(ty, charge)?;
                        if matches!(spec, Spec::Descriptor(_)) {
                            return Err(Diagnostic::unsupported(
                                "proof descriptor union construction",
                                ty.span,
                            ));
                        }
                        self.spec_type(spec, ty.span)
                    })
                    .collect::<Result<Vec<_>>>()?;
                Ok(Spec::Data(Type::union(types)))
            }
            TypeKind::List { element, size } => {
                let Some(size) = size else {
                    return Err(Diagnostic::unsupported("borrowed slice types", expr.span));
                };
                let element = self.source_type(element, charge)?;
                let capacity = if self.type_work.as_ref().is_some_and(|work| work.hint) {
                    self.extent_hint(size)?
                } else {
                    self.list_extent(size)?
                };
                Ok(Spec::Data(self.list_type(element, capacity, expr.span)?))
            }
            TypeKind::Reference { value, mutable } => {
                if *mutable {
                    let ty = self.source_type(value, charge)?;
                    return Ok(Spec::Data(self.exclusive_type(ty, expr.span)?));
                }
                let ty = self.source_type(value, charge)?;
                Ok(Spec::Data(self.reference_type(ty, expr.span)?))
            }
            TypeKind::Unsupported(feature) => Err(Diagnostic::unsupported(feature, expr.span)),
        }
    }

    pub(crate) fn construct_type(&mut self, expr: &ast::TypeExpr) -> Result<Type> {
        self.construction_root(expr.span, |checker| checker.source_type(expr, true))
    }

    #[cfg(test)]
    pub(crate) fn ty(&mut self, expr: &ast::TypeExpr) -> Result<Type> {
        let spec = self.spec(expr)?;
        self.spec_type(spec, expr.span)
    }

    pub(crate) fn source_function(&mut self, expr: &ast::TypeExpr, charge: bool) -> Result<Type> {
        let spec = self.source_spec(expr, charge)?;
        if matches!(spec, Spec::Descriptor(_)) {
            return Err(Diagnostic::unsupported(
                "proof descriptor function signatures",
                expr.span,
            ));
        }
        if matches!(spec, Spec::Meta) {
            return Err(Diagnostic::unsupported(
                "type-producing function signatures",
                expr.span,
            ));
        }
        self.spec_type(spec, expr.span)
    }

    pub(crate) fn type_literal(&mut self, expr: &ast::TypeExpr) -> Result<Type> {
        let spec = self.spec(expr)?;
        self.literal_type(spec, expr.span)
    }

    pub(crate) fn literal_type(&mut self, spec: Spec, span: Span) -> Result<Type> {
        if let Spec::Descriptor(ty) = spec {
            return Err(Diagnostic::unsupported(
                format!("first-class {} type values", ty.name()),
                span,
            ));
        }
        if matches!(spec, Spec::Meta) {
            return Err(Diagnostic::unsupported(
                "first-class core.Type values",
                span,
            ));
        }
        self.spec_type(spec, span)
    }

    pub(crate) fn spec_type(&mut self, spec: Spec, span: Span) -> Result<Type> {
        match spec {
            Spec::Generic(_) => Err(Self::error("E212", "generic type requires arguments", span)),
            Spec::Capability(capability) => Err(Self::error(
                "E207",
                format!(
                    "use `{}` as a generic requirement instead of a storage type",
                    capability.name()
                ),
                span,
            )),
            Spec::Descriptor(ty) => Err(Self::error(
                "E223",
                format!(
                    "{} is a compile-time-only descriptor with no runtime representation",
                    ty.name()
                ),
                span,
            )),
            Spec::Meta => Err(Self::error(
                "E211",
                "core.Type has no runtime representation",
                span,
            )),
            Spec::Data(ty) if ty.has_drop() => Err(Diagnostic::unsupported(
                "storage requiring owning cleanup schedules",
                span,
            )),
            Spec::Data(ty) => {
                if let Some(model) = &mut self.documentation {
                    model.record_type(span, &ty)?;
                }
                Ok(ty)
            }
            Spec::Function { .. } => Err(Diagnostic::unsupported("stored function pointers", span)),
        }
    }

    pub(super) fn label_target(scopes: &[super::Scope], name: &str, span: Span) -> Result<usize> {
        scopes
            .iter()
            .rev()
            .find_map(|scope| scope.labels.get(name))
            .copied()
            .ok_or_else(|| Self::error("E201", format!("unknown enclosing label `'{name}`"), span))
    }

    pub(super) fn scope_restart(member: &str, span: Span) -> Result<bool> {
        match member {
            "leave" => Ok(false),
            "restart" => Ok(true),
            _ => Err(Self::error(
                "E201",
                format!("unknown label operation `{member}`"),
                span,
            )),
        }
    }

    pub(super) fn scope_arguments(args: &[ast::Expr], span: Span) -> Result<()> {
        if !args.is_empty() {
            return Err(Self::error(
                "E212",
                "scope operations take no arguments",
                span,
            ));
        }
        Ok(())
    }

    pub(crate) fn label(&self, name: &str, span: Span) -> Result<usize> {
        let id = Self::label_target(&self.scopes, name, span)?;
        if !self
            .frames
            .iter()
            .any(|frame| frame.id == id && frame.owner == self.owner)
        {
            return Err(Self::error(
                "E201",
                format!("label `'{name}` is outside this function"),
                span,
            ));
        }
        Ok(id)
    }

    pub(crate) fn binding_symbol(&mut self, expr: &ast::Expr) -> Result<Option<Value>> {
        let mut form = expr;
        while let ExprKind::Group(value) = &form.kind {
            form = value;
        }
        if let ExprKind::Call { callee, .. } = &form.kind
            && self.helper_callee(callee).is_some()
        {
            return self.type_value(expr).map(|ty| Some(Value::Type(ty)));
        }
        if let ExprKind::TypeValue(ty) = &form.kind {
            let charge = !super::type_values::transparent_type(form);
            return self.construction_root(expr.span, |checker| {
                if charge {
                    checker.type_work.as_mut().unwrap().logical.charge(1, 0)?;
                }
                let spec = checker.source_spec(ty, charge)?;
                checker
                    .literal_type(spec, ty.span)
                    .map(|ty| Some(Value::Type(ty)))
            });
        }
        let symbol = self.symbol(expr)?;
        if !matches!(form.kind, ExprKind::TypeQuery(_)) {
            let ty = match &symbol {
                Some(Value::Type(ty)) => Some(ty.clone()),
                Some(Value::Foundation(Item::Type(ty))) => Some(Type::Foundation(*ty)),
                _ => None,
            };
            if let Some(ty) = ty {
                self.construction_root(expr.span, |checker| {
                    checker.type_work.as_mut().unwrap().logical.charge(1, 0)?;
                    if matches!(form.kind, ExprKind::Field { .. }) {
                        checker.charge_ancestors(form)?;
                    }
                    checker.type_work.as_mut().unwrap().logical_type(&ty)
                })?;
            }
        }
        Ok(symbol)
    }

    pub(crate) fn symbol(&mut self, expr: &ast::Expr) -> Result<Option<Value>> {
        let number = self.numeric_expression(expr);
        let expr = number.as_deref().unwrap_or(expr);
        match &expr.kind {
            ExprKind::Name(name) => Ok(Some(self.value(name, expr.span)?)),
            ExprKind::Group(value) => self.symbol(value),
            ExprKind::Import(name) => {
                if let Some(target) = self.imports.get(&expr.span.start).cloned() {
                    return self.import_module(&target, expr.span).map(Some);
                }
                if self.checking_manifest()
                    && super::manifest::effect_module(name)
                    && Module::resolve(name).is_none()
                {
                    return Ok(Some(Value::Manifest(std::sync::Arc::new(
                        super::manifest::Kind::Import(name.clone()),
                    ))));
                }
                let module = Module::resolve(name).ok_or_else(|| {
                    Diagnostic::unsupported(format!("module import `@\"{name}\"`"), expr.span)
                })?;
                Ok(Some(Value::Module(module)))
            }
            ExprKind::TypeValue(ty) => Ok(Some(Value::Type(self.type_literal(ty)?))),
            ExprKind::TypeQuery(_) => Ok(Some(Value::Type(self.type_value(expr)?))),
            ExprKind::Field { value, name } => {
                if let ExprKind::Label(label) = &value.kind {
                    let target = self.label(label, expr.span)?;
                    return Ok(Some(Value::Control {
                        target,
                        restart: Self::scope_restart(name, expr.span)?,
                        owner: self.owner,
                    }));
                }
                let symbol = self.symbol(value)?;
                if let Some(Value::Pending(_)) = symbol {
                    return Err(
                        if ["always", "never", "indeterminable"].contains(&name.as_str()) {
                            Diagnostic::unsupported("pending proof scalar projections", expr.span)
                        } else {
                            Self::error(
                                "E201",
                                format!("proof.Result has no field `{name}`"),
                                expr.span,
                            )
                        },
                    );
                }
                if let Some(Value::FileModule { id, ty }) = &symbol {
                    return self.module_member(*id, ty, name, expr.span);
                }
                if let Some(Value::Manifest(kind)) = &symbol
                    && let super::manifest::Kind::Fields(fields) = kind.as_ref()
                {
                    let input = fields.get(name).ok_or_else(|| {
                        Self::error("E201", format!("unknown record field `{name}`"), expr.span)
                    })?;
                    return super::manifest::symbol(
                        &input.kind,
                        expr.span,
                        self.checking_manifest(),
                    )
                    .map(Some);
                }
                if self.checking_manifest()
                    && let Some(Value::Manifest(kind)) = &symbol
                    && let Some(effect) = super::manifest::effect_member(kind, name)
                {
                    return Ok(Some(effect));
                }
                if let Some(Value::Module(module)) = symbol {
                    let result = match (module, name.as_str()) {
                        (Module::Core, "Type") => {
                            return Err(Diagnostic::unsupported(
                                "first-class core.Type values",
                                expr.span,
                            ));
                        }
                        (Module::Proof, "revision") => Value::Static {
                            value: Constant::Int(1),
                            ty: Type::Int {
                                bits: 32,
                                signed: false,
                            },
                        },
                        (Module::Core, "true") => Value::Constant(Constant::Bool(true)),
                        (Module::Core, "false") => Value::Constant(Constant::Bool(false)),
                        (Module::Core, "null") => Value::Constant(Constant::Null),
                        (Module::Debug, "print") => Value::Print,
                        (Module::Debug, "panic") => Value::Panic,
                        (Module::Core, name) if Self::primitive(name).is_some() => {
                            Value::Type(Self::primitive(name).expect("primitive"))
                        }
                        _ if module.item(name).is_some() => {
                            Value::Foundation(module.item(name).expect("resolved item"))
                        }
                        _ if module.partial() => {
                            return Err(Diagnostic::unsupported(
                                format!("module member `{}.{name}`", module.name()),
                                expr.span,
                            ));
                        }
                        _ => {
                            return Err(Self::error(
                                "E201",
                                format!(
                                    "module `{}` has no supported member `{name}`",
                                    module.name()
                                ),
                                expr.span,
                            ));
                        }
                    };
                    return Ok(Some(result));
                }
                Ok(None)
            }
            _ => Ok(None),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    pub(crate) fn capability_names_and_aliases_follow_the_lexical_type_namespace() {
        let source = r#"m:@"memory";t:@"tasks";tasks:t;<Clone>:<m.Copy>;<Move>:<tasks.Send>;<Share>:<t.Sync>;<Also>:<Clone>;Clone:7"#;
        let tree = crate::parser::parse(source).unwrap();
        let mut checker = Checker::new();
        checker.block_start(&tree, None, None, false).unwrap();
        for stmt in &tree.stmts {
            checker.stmt(stmt).unwrap();
        }
        for (name, expected) in [
            ("Clone", Capability::Copy),
            ("Move", Capability::Send),
            ("Share", Capability::Sync),
            ("Also", Capability::Copy),
        ] {
            let spec = checker.named_spec(name, tree.span).unwrap();
            assert!(matches!(&spec, Spec::Capability(found) if *found == expected));
            assert_eq!(
                super::super::documentation::spec_name(&spec),
                expected.name()
            );
        }
        assert!(matches!(
            checker.value("Clone", tree.span).unwrap(),
            Value::Local { .. }
        ));
        assert!(checker.functions.is_empty());
        assert_eq!(checker.locals.len(), 1);
    }

    #[test]
    pub(crate) fn capabilities_do_not_grant_storage_or_privileges_to_same_spelled_values() {
        let source =
            r#"m:@"memory";t:@"tasks";-><Dup>:<m.Copy>;-><Transfer>:<t.Send>;-><Share>:<t.Sync>"#;
        let program = crate::compile(source).unwrap();
        assert!(program.locals.is_empty() && program.body.stmts.is_empty());
        for (source, code) in [
            (r#"m:@"memory";v<m.Copy>:1"#, "E207"),
            (r#"t:@"tasks";<Share>:<t.Sync>;v<Share>:true"#, "E207"),
            (r#"t:@"tasks";<Record>:<{member<t.Send>}>"#, "E207"),
            (r#"memory:{->Copy:true};<Alias>:<memory.Copy>"#, "E202"),
            (r#"m:@"memory";{m:7;<Alias>:<m.Copy>}"#, "E202"),
            (r#"m:@"memory";<Alias>:<m.Send>"#, "B001"),
            (r#"t:@"tasks";<Alias>:<t.Copy>"#, "B001"),
        ] {
            assert_eq!(
                crate::compile(source).unwrap_err()[0].code,
                code,
                "{source}"
            );
        }
    }

    #[test]
    pub(crate) fn metatype_aliases_resolve_without_runtime_types_or_storage() {
        let program =
            crate::compile("c:@\"core\";alias:c;<Kind>:<alias.Type>;<Again>:<Kind>").unwrap();
        assert!(program.locals.is_empty());
        assert!(program.body.stmts.is_empty());
        let mut checker = Checker::new();
        let span = Span::new(0, 1);
        checker
            .declare("c", Value::Module(Module::Core), span)
            .unwrap();
        let ty = ast::TypeExpr {
            span,
            kind: TypeKind::Name("c.Type".into()),
        };
        assert!(matches!(checker.spec(&ty).unwrap(), Spec::Meta));
        assert_eq!(checker.ty(&ty).unwrap_err().code, "E211");
        assert!(checker.locals.is_empty());
        crate::compile("<Type>:<int32>;n<Type>:4").unwrap();
    }

    #[test]
    pub(crate) fn metatype_results_need_no_runtime_storage_or_function() {
        let program = crate::compile("c:@\"core\";f<c.Type>:(){-><int32>}").unwrap();
        assert!(program.functions.is_empty());
        assert!(program.locals.is_empty() && program.body.stmts.is_empty());
    }

    #[test]
    pub(crate) fn metatype_storage_and_function_boundaries_remain_closed() {
        for (source, code) in [
            ("c:@\"core\";x<c.Type>:4", "E207"),
            ("c:@\"core\";<R>:<{field<c.Type>}>", "E211"),
            ("c:@\"core\";<R>:<c.Type[1]>", "E211"),
            ("c:@\"core\";<R>:<&c.Type>", "E211"),
            ("c:@\"core\";<R>:<c.Type><null>", "E211"),
            ("c:@\"core\";f<int32>:(t<c.Type>){->4}", "B001"),
            ("c:@\"core\";<F>:<(c.Type)->int32>", "B001"),
            ("c:@\"core\";value:c.Type", "B001"),
            ("c:@\"core\";value:<c.Type>", "B001"),
        ] {
            let error = crate::compile(source).unwrap_err().remove(0);
            assert_eq!(error.code, code, "{source}: {error:?}");
        }
    }
}
