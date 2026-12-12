use super::{Capability, Checker, Parameters, Result, Spec};
use crate::ast::{Binder, Block, ExprKind, Param, Span, Stmt, StmtKind, TypeExpr};
use crate::check::{Value, dependencies::BindingIdentity};
use crate::diagnostic::Diagnostic;
use crate::hir::Type;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

mod bodies;
mod hints;
mod inference;
mod instances;
mod patterns;
pub(super) use patterns::Pattern;

pub(super) struct Signature {
    bounds: Vec<Vec<Capability>>,
    pub(super) params: Vec<Pattern>,
    pub(super) result: Option<Pattern>,
    types: BTreeMap<String, Spec>,
}

pub(crate) struct Function {
    pub(in crate::check) point: crate::hir::PointId,
    pub(self) name: String,
    pub(self) binders: Vec<Binder>,
    pub(self) params: Vec<Param>,
    pub(self) result: Option<TypeExpr>,
    pub(self) body: Block,
    pub(self) signature: Signature,
}

impl Function {
    pub(in crate::check) fn parameter_target(
        &self,
        names: &[String],
        span: Span,
    ) -> Result<Option<usize>> {
        let Some((param, mut ty)) = self
            .params
            .iter()
            .zip(&self.signature.params)
            .find(|(param, _)| param.name == names[0])
        else {
            return Ok(None);
        };
        for name in &names[1..] {
            while let Pattern::Reference(value, _) = ty {
                ty = value;
            }
            let Pattern::Record { fields, .. } = ty else {
                return Err(Checker::error(
                    "E802",
                    "documentation member requires a record",
                    span,
                ));
            };
            ty = &fields
                .get(name)
                .ok_or_else(|| {
                    Checker::error(
                        "E802",
                        format!("unknown documentation field `{name}`"),
                        span,
                    )
                })?
                .0;
        }
        Ok(Some(param.span.start))
    }

    pub(in crate::check) fn description(&self) -> String {
        let binders = self
            .binders
            .iter()
            .zip(&self.signature.bounds)
            .map(|(binder, bounds)| {
                let mut name = format!(":{}", binder.name);
                if !bounds.is_empty() {
                    name.push_str(" : ");
                    name.push_str(
                        &bounds
                            .iter()
                            .map(crate::check::documentation::capability_name)
                            .collect::<Vec<_>>()
                            .join(" & "),
                    );
                }
                name
            })
            .collect::<Vec<_>>();
        let params = self
            .signature
            .params
            .iter()
            .map(|ty| ty.describe(&self.binders))
            .collect::<Vec<_>>();
        let result = self
            .signature
            .result
            .as_ref()
            .expect("checked generic result");
        format!(
            "<{}>({})->{}",
            binders.join(","),
            params.join(","),
            result.describe(&self.binders)
        )
    }
}

impl Pattern {
    pub(super) fn describe(&self, binders: &[Binder]) -> String {
        match self {
            Self::Param(index) => binders[*index].name.clone(),
            Self::Scalar(ty) => crate::documentation::model::type_name(ty),
            Self::Reference(inner, exclusive) => {
                let mode = if *exclusive { "&!" } else { "&" };
                format!("{mode}{}", inner.describe(binders))
            }
            Self::List(inner, count) => format!("{}[{count}]", inner.describe(binders)),
            Self::Union(members) => members
                .iter()
                .map(|ty| format!("<{}>", ty.describe(binders)))
                .collect(),
            Self::Record { primary, fields } => {
                let mut parts = Vec::new();
                if !matches!(primary.as_ref(), Self::Scalar(Type::Null)) {
                    parts.push(format!("-><{}>", primary.describe(binders)));
                }
                for (name, (field, mutable)) in fields {
                    let mode = if *mutable { ":=" } else { "" };
                    parts.push(format!("{name}<{}>{mode}", field.describe(binders)));
                }
                format!("{{{}}}", parts.join(";"))
            }
        }
    }
}

impl Checker {
    pub(in crate::check) fn template_initializer(span: Span) -> Diagnostic {
        Self::error(
            "E207",
            "a generic function template is not a runtime value, wrap a concrete call in a function",
            span,
        )
    }

    pub(in crate::check) fn declare_generic(&mut self, stmt: &Stmt) -> Result<()> {
        let StmtKind::GenericFunction {
            name,
            binders,
            ty,
            value,
            exported,
        } = &stmt.kind
        else {
            unreachable!("generic function declaration")
        };
        let ExprKind::Function { params, body } = &value.kind else {
            return Err(Self::error(
                "E004",
                "expected a generic function body",
                value.span,
            ));
        };
        if *exported {
            if self.owner != 0
                || self
                    .frames
                    .last()
                    .is_none_or(|frame| frame.id != self.module.block)
            {
                return Err(Diagnostic::unsupported(
                    "non-top-level generic function exports",
                    stmt.span,
                ));
            }
            self.charge_function_export(name, 0, stmt.span)?;
            self.check_function_export(name, false, stmt.span)?;
        }
        let header = Span::new(stmt.span.start, body.span.start);
        let signature = self.generic_signature(binders, ty.as_ref(), params, *exported, header)?;
        let point = self.point.expect("generic declaration");
        let mut function = Function {
            point,
            name: name.clone(),
            binders: binders.clone(),
            params: params.clone(),
            result: ty.clone(),
            body: body.clone(),
            signature,
        };
        let inferred = self.generic_body(
            &function.signature,
            &function.binders,
            &function.params,
            &function.body,
        )?;
        function.signature.result.get_or_insert(inferred);
        if let Some(model) = &mut self.documentation {
            let inferred = function
                .signature
                .result
                .as_ref()
                .unwrap()
                .describe(binders);
            model.record_template(binders, params, ty.as_ref(), &inferred, stmt.span)?;
        }
        let function = Arc::new(function);
        self.declare(&function.name, Value::Generic(function.clone()), stmt.span)?;
        if *exported {
            self.module
                .values
                .insert(name.clone(), Value::Generic(function));
        }
        self.identity_binding_endpoint(point, BindingIdentity::Generic(point), stmt.span)
    }

    pub(self) fn generic_signature(
        &mut self,
        binders: &[Binder],
        result: Option<&TypeExpr>,
        params: &[Param],
        exported: bool,
        header: Span,
    ) -> Result<Signature> {
        let mut names = Parameters::new(binders)?;
        if exported && result.is_none() && binders.len() != 1 {
            return Err(Self::error(
                "E214",
                "exported generic function requires a result annotation",
                header,
            ));
        }

        self.construction_root(header, |checker| {
            names.resolve(checker, "generic type binders")?;
            if names
                .bounds
                .iter()
                .flatten()
                .any(|bound| matches!(bound, Capability::Call(_)))
            {
                return Err(Diagnostic::unsupported("generic type binders", header));
            }
            let mut types = BTreeMap::new();
            if let Some(result) = result {
                checker.alias_body(result, &names, &mut types, true)?;
            }
            let mut values = BTreeSet::new();
            for param in params {
                if !values.insert(&param.name) {
                    return Err(Self::error(
                        "E203",
                        format!("duplicate parameter `{}`", param.name),
                        param.span,
                    ));
                }
                checker.alias_body(&param.ty, &names, &mut types, true)?;
            }
            let vars = names.vars;
            let result = match result {
                Some(ty) => Some(checker.pattern(ty, &vars, &types)?),
                None if binders.len() == 1 => Some(Pattern::Param(0)),
                None => None,
            };
            let params = params
                .iter()
                .map(|param| checker.pattern(&param.ty, &vars, &types))
                .collect::<Result<_>>()?;
            Ok(Signature {
                bounds: names.bounds,
                params,
                result,
                types,
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check::tests::rejects;

    #[test]
    pub(crate) fn generic_declarations_share_identity_but_create_no_runtime_function() {
        let source = "->identity<:T>:(x<T>){->x};same:identity;second<:K,:V>:(k<K>,v<V>){->v}";
        let program = crate::compile(source).unwrap();
        assert!(
            program.functions.is_empty()
                && program.locals.is_empty()
                && program.body.stmts.is_empty()
        );

        let mut checker = Checker::new();
        let mut tree = crate::parser::parse(source).unwrap();
        tree.stmts.pop();
        checker.block(&tree, None, None).unwrap();
        let Value::Generic(export) = &checker.module.values["identity"] else {
            panic!()
        };
        assert_eq!(export.description(), "<:T>(T)->T");
        assert!(checker.points[export.point].complete);
        assert!(checker.invocations.is_empty() && checker.functions.is_empty());
        assert!(
            checker
                .endpoints
                .contains_key(&crate::check::SequenceSource::Stmt(export.point))
        );
        let mut checker = Checker::new();
        let tree = crate::parser::parse("f<:T>:(x<T>){->x};alias:f").unwrap();
        checker.block_start(&tree, None, None, false).unwrap();
        for stmt in &tree.stmts {
            checker.stmt(stmt).unwrap();
        }
        let Value::Generic(first) = checker.value("f", tree.span).unwrap() else {
            panic!()
        };
        let Value::Generic(second) = checker.value("alias", tree.span).unwrap() else {
            panic!()
        };
        assert!(Arc::ptr_eq(&first, &second));
    }

    #[test]
    pub(crate) fn generic_function_declarations_enforce_binding_and_export_rules() {
        for (source, code) in [
            ("f<:T>:(x<T>){->x};f:1", "E203"),
            ("->f<:T>:(x<T>){->x};->f:1", "E205"),
            ("->f:1;->f<:T>:(x<T>){->x}", "E205"),
            ("f<:T>:(x<T>){->x};->alias:f", "E214"),
            ("f<:T>:(x<T>){->x};->alias<(int32)->int32>:f", "E207"),
            ("f<:T>:(x<T>){->x};alias<(int32)->int32>:f", "E207"),
            ("f<:T>:(x<T>){->x};alias<Missing>:f", "E202"),
            ("|true|->f<:T>:(x<T>){->x}", "B001"),
            ("{->f<:T>:(x<T>){->x}}", "B001"),
        ] {
            rejects(source, code);
        }
    }

    #[test]
    pub(crate) fn generic_headers_validate_unused_declarations_and_explicit_results() {
        for (source, code) in [
            ("f<:T,:T><T>:(x<T>){->x}", "E203"),
            ("f<:T>:(x<T>,x<T>){->x}", "E203"),
            ("->f<:T,:V>:(x<T>,y<V>){->x}", "E214"),
            ("f<:T><Missing>:(x<T>){->x}", "E202"),
            ("f<:T>:(x<Unknown>){->x}", "E202"),
            ("f<:T><Row<T>>:(x<T>){->x}", "E202"),
            ("<Row<:A,:B>>:<A>;f<:T><Row<T>>:(x<T>){->x}", "E212"),
            ("<Row<:A>>:<A>;f<:Row><Row<int8>>:(x<Row>){->x}", "E212"),
        ] {
            rejects(source, code);
        }
    }

    #[test]
    pub(crate) fn generic_headers_keep_binders_separate_from_values_and_free_types() {
        let tree = crate::parser::parse("<K>:<uint8>;<Slot<:X>>:<{value<X>}>;->make<:K,:V><Slot<K>>:(K<K>,data<V>,flag<boolean>){->K}").unwrap();
        let mut checker = Checker::new();
        for stmt in &tree.stmts[..2] {
            checker.stmt(stmt).unwrap();
        }
        let stmt = &tree.stmts[2];
        let StmtKind::GenericFunction {
            binders, ty, value, ..
        } = &stmt.kind
        else {
            panic!()
        };
        let ExprKind::Function { params, body } = &value.kind else {
            panic!()
        };
        let header = Span::new(stmt.span.start, body.span.start);
        let signature = checker
            .generic_signature(binders, ty.as_ref(), params, true, header)
            .unwrap();
        assert_eq!(
            signature.params,
            [
                Pattern::Param(0),
                Pattern::Param(1),
                Pattern::Scalar(Type::Bool)
            ]
        );
        let Some(Pattern::Record { fields, .. }) = signature.result else {
            panic!()
        };
        assert_eq!(fields["value"], (Pattern::Param(0), false));
        assert!(checker.functions.is_empty() && checker.locals.is_empty());
        assert!(checker.type_work.is_none());
        assert!(matches!(
            checker.named_spec("K", header).unwrap(),
            Spec::Data(Type::Int {
                bits: 8,
                signed: false
            })
        ));
        assert!(checker.named_spec("V", header).is_err());
    }
}
