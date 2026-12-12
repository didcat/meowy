use super::{Checker, Result, Spec, Value};
use crate::ast::{Block, Expr, ExprKind, Param, Span, StmtKind, TypeExpr, TypeKind};
use crate::diagnostic::Diagnostic;
use crate::hir::Type;
use std::collections::BTreeMap;
use std::sync::Arc;

pub(crate) struct Helper {
    pub(super) params: Vec<(String, Spec)>,
    pub(super) body: Block,
    pub(super) types: BTreeMap<String, Spec>,
}

impl Checker {
    pub(super) fn type_helper(
        &mut self,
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
        if body.stmts.len() != 1 {
            return Err(Diagnostic::unsupported(
                "type helpers without a single emission",
                body.span,
            ));
        }

        let mut helper = Helper {
            params,
            body: body.clone(),
            types: BTreeMap::new(),
        };
        let stmt = &helper.body.stmts[0];
        let StmtKind::Emit {
            label: None,
            name: None,
            ty: None,
            mutable: false,
            value,
        } = &stmt.kind
        else {
            return Err(Diagnostic::unsupported("type helper body", stmt.span));
        };

        let by_name = helper
            .params
            .iter()
            .map(|(name, ty)| (name.as_str(), ty))
            .collect();
        self.helper_result(value, &by_name, &mut helper.types)?;

        Ok(Value::Helper(Arc::new(helper)))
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
            TypeKind::Name(name) if !name.contains('.') => {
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
