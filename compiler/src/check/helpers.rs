use super::{Checker, Result, Spec, Value};
use crate::ast::{Block, Expr, ExprKind, Param, Span, StmtKind, TypeExpr, TypeKind};
use crate::diagnostic::Diagnostic;
use crate::hir::Type;
use std::collections::BTreeMap;
use std::sync::Arc;

mod scopes;

pub(crate) struct Helper {
    pub(super) params: Vec<(String, Spec)>,
    pub(super) body: Block,
    pub(super) types: BTreeMap<String, Spec>,
}

impl Checker {
    pub(super) fn type_helper(
        &mut self,
        name: &str,
        annotation: &TypeExpr,
        params: &[Param],
        body: &Block,
        span: Span,
    ) -> Result<Value> {
        let header = Span::new(span.start, body.span.start);
        let params = self.construction_root(header, |checker| {
            checker.source_spec(annotation, true)?;
            let mut names = std::collections::BTreeSet::new();
            let mut args = Vec::new();
            for param in params {
                if !names.insert(&param.name) {
                    return Err(Self::error(
                        "E203",
                        format!("duplicate parameter `{}`", param.name),
                        param.span,
                    ));
                }
                let spec = checker.source_spec(&param.ty, true)?;
                if !matches!(spec, Spec::Meta | Spec::Data(Type::Int { .. })) {
                    return Err(Diagnostic::unsupported(
                        "type helper parameter kind",
                        param.span,
                    ));
                }
                args.push((param.name.clone(), spec));
            }
            Ok(args)
        })?;

        if body.label.is_some() {
            return Err(Diagnostic::unsupported("labeled type helpers", body.span));
        }

        let by_name = params
            .iter()
            .map(|(name, ty)| (name.as_str(), ty))
            .collect();
        let mut types = BTreeMap::new();
        let mut emitted = false;
        let mut completes = true;
        for stmt in &body.stmts {
            match &stmt.kind {
                StmtKind::Emit {
                    label: None,
                    name: None,
                    ty: None,
                    mutable: false,
                    value,
                } => {
                    self.helper_effect(name, &by_name, value)?;
                    self.helper_result(value, &by_name, &mut types)?;
                    if emitted && completes {
                        return Err(Self::error(
                            "E205",
                            "duplicate type helper result",
                            stmt.span,
                        ));
                    }
                    emitted = true;
                }
                StmtKind::Expr(Expr {
                    kind: ExprKind::Block(block),
                    ..
                }) => {
                    completes &= self.helper_scope(block)?.completes();
                }
                StmtKind::Expr(value) | StmtKind::Bind { value, .. } => {
                    self.helper_effect(name, &by_name, value)?;
                    return Err(Diagnostic::unsupported("type helper statement", stmt.span));
                }
                _ => return Err(Diagnostic::unsupported("type helper body", stmt.span)),
            }
        }
        if completes && !emitted {
            return Err(Self::error(
                "E204",
                "type helper must initialize its result",
                body.span,
            ));
        }

        Ok(Value::Helper(Arc::new(Helper {
            params,
            body: body.clone(),
            types,
        })))
    }

    pub(self) fn helper_effect(
        &mut self,
        name: &str,
        params: &BTreeMap<&str, &Spec>,
        mut expr: &Expr,
    ) -> Result<()> {
        while let ExprKind::Group(inner) = &expr.kind {
            expr = inner;
        }
        let callee = match &expr.kind {
            ExprKind::Call { callee, .. } | ExprKind::Dispatch { callee, .. } => callee,
            _ => return Ok(()),
        };
        let mut root = callee.as_ref();
        while let ExprKind::Group(value) | ExprKind::Field { value, .. } = &root.kind {
            root = value;
        }
        if root
            .spelling()
            .is_some_and(|base| base == name || params.contains_key(base))
        {
            return Ok(());
        }
        let effect = match self.hint_symbol(callee) {
            Some(Value::Print) => "debug.print",
            Some(Value::Panic) => "debug.panic",
            _ => return Ok(()),
        };

        Err(Self::error(
            "E219",
            format!("type helper `{name}` calls forbidden operation `{effect}`"),
            expr.span,
        ))
    }

    pub(self) fn helper_result(
        &mut self,
        expr: &Expr,
        params: &BTreeMap<&str, &Spec>,
        types: &mut BTreeMap<String, Spec>,
    ) -> Result<()> {
        match &expr.kind {
            ExprKind::Group(value) => self.helper_result(value, params, types),
            ExprKind::TypeValue(ty) => self.helper_type(ty, params, types),
            _ => self.helper_parameter(expr, params, true),
        }
    }

    pub(self) fn helper_type(
        &mut self,
        ty: &TypeExpr,
        params: &BTreeMap<&str, &Spec>,
        types: &mut BTreeMap<String, Spec>,
    ) -> Result<()> {
        if !self.flow.spend(1) {
            return Err(Diagnostic::unsupported(
                "type helper definition budget exhausted",
                ty.span,
            ));
        }
        match &ty.kind {
            TypeKind::Computed(expr) => self.helper_result(expr, params, types),
            TypeKind::Name(name) => {
                let spec = self.spec(ty)?;
                if !matches!(spec, Spec::Data(_)) {
                    return Err(Diagnostic::unsupported(
                        "non-data type helper members",
                        ty.span,
                    ));
                }
                Self::charge_spec(&spec, &mut self.flow, ty.span)?;
                types.insert(name.clone(), spec);
                Ok(())
            }
            TypeKind::Apply { name, args } => {
                let alias = self.generic_alias(name, args.len(), ty.span)?;
                types.insert(name.clone(), Spec::Generic(alias));
                for arg in args {
                    self.helper_type(arg, params, types)?;
                }
                Ok(())
            }
            TypeKind::List {
                element,
                size: Some(size),
            } => {
                self.helper_type(element, params, types)?;
                self.helper_parameter(size, params, false)
            }
            TypeKind::Union(items) => {
                for item in items {
                    self.helper_type(item, params, types)?;
                }
                Ok(())
            }
            _ => Err(Diagnostic::unsupported("type helper constructor", ty.span)),
        }
    }

    pub(self) fn helper_parameter(
        &self,
        expr: &Expr,
        params: &BTreeMap<&str, &Spec>,
        meta: bool,
    ) -> Result<()> {
        let Some(name) = expr.spelling() else {
            return Err(Diagnostic::unsupported("type helper operand", expr.span));
        };
        if let Some(spec) = params.get(name) {
            if meta != matches!(spec, Spec::Meta) {
                return Err(Self::error(
                    "E207",
                    format!("incompatible use of parameter `{name}`"),
                    expr.span,
                ));
            }
            return Ok(());
        }
        if matches!(expr.kind, ExprKind::Int(_)) && self.numeric_name(expr).is_none() {
            if meta {
                return Err(Self::error(
                    "E207",
                    "type helper must produce core.Type",
                    expr.span,
                ));
            }
            return Ok(());
        }
        self.value(name, expr.span)?;
        Err(Diagnostic::unsupported(
            "captured type helper values",
            expr.span,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check::{dependencies::BindingIdentity, tests::rejects};

    #[test]
    pub(crate) fn helper_declarations_retain_lexical_types_without_runtime_storage() {
        let source = r#"c:@"core";<Kind>:<c.Type>;<Missing>:<null>;maybe<Kind>:(t<Kind>){-><(t)><Missing>};copy:maybe"#;
        let program = crate::compile(source).unwrap();
        assert!(program.body.stmts.is_empty());
        assert!(program.locals.is_empty() && program.functions.is_empty());

        let mut checker = Checker::new();
        for stmt in crate::parser::parse(source).unwrap().stmts {
            checker.stmt(&stmt).unwrap();
        }
        let value = checker.value("copy", Span::default()).unwrap();
        assert_eq!(
            BindingIdentity::capture(&value),
            Some(BindingIdentity::Helper)
        );
        let Value::Helper(helper) = value else {
            panic!()
        };
        assert!(matches!(helper.types["Missing"], Spec::Data(Type::Null)));
        assert_eq!(helper.body.stmts.len(), 1);
        assert_eq!(
            checker.doc_value_name(&Value::Helper(helper)),
            "(core.Type)->core.Type"
        );

        let ordinary = crate::compile("<Type>:<uint8>;f<Type>:(x<Type>){->x};x:f(1)").unwrap();
        assert_eq!(ordinary.functions.len(), 1);
    }

    #[test]
    pub(crate) fn type_helpers_reject_resolved_debug_effects_without_execution() {
        for (body, site, effect) in [
            ("d.print(1);-><int8>", "d.print(1)", "debug.print"),
            ("-><int8>;log(2)", "log(2)", "debug.print"),
            ("v:(d.print(3));-><int8>", "d.print(3)", "debug.print"),
            ("->stop(4)", "stop(4)", "debug.panic"),
            ("5.(log);-><int8>", "5.(log)", "debug.print"),
        ] {
            let source =
                format!(r#"d:@"debug";log:d.print;stop:d.panic;make<Type>:(t<Type>){{{body}}}"#);
            let error = crate::compile(&source).unwrap_err().remove(0);
            assert_eq!(error.code, "E219", "{source}: {error:?}");
            assert!(error.message.contains("make") && error.message.contains(effect));
            assert_eq!(&source[error.span.start..error.span.end], site);
        }
        for source in [
            r#"d:@"debug";make<Type>:(d<usize>){d.print(1);-><int8>}"#,
            r#"d:@"debug";{d<Type>:(){d.print(1);-><int8>}}"#,
            r#"d:@"debug";{d:{->print:1};make<Type>:(){d.print(1);-><int8>}}"#,
        ] {
            rejects(source, "B001");
        }
        rejects("f<Type>:(){}", "E204");
        rejects("f<Type>:(){-><int32>;-><uint8>}", "E205");
    }

    #[test]
    pub(crate) fn helper_declarations_check_parameters_and_bodies_before_use() {
        for (source, code) in [
            ("f<Type>:(t<Type>,t<usize>){->t}", "E203"),
            ("f<Type>:(t<Missing>){->t}", "E202"),
            ("f<Type>:(t<Type>){-><Missing>}", "E202"),
            ("f<Type>:(t<Type>){-><(missing)>}", "E201"),
            ("f<Type>:(t<Type>){-><int32[t]>}", "E207"),
            ("f<Type>:(n<usize>){->n}", "E207"),
            ("f<Type>:(t<Type>){->1}", "E207"),
            ("f<Type>:(t<Type>){->t};f:0", "E203"),
            ("f<Type>:(t<Type>){->t};d:@\"debug\";d.print(f)", "B001"),
        ] {
            rejects(source, code);
        }
    }
}
