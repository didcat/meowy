use super::{Checker, Result, Spec};
use crate::ast::{Binder, ExprKind, Param, Span, Stmt, StmtKind, TypeExpr};
use crate::diagnostic::Diagnostic;
use std::collections::{BTreeMap, BTreeSet};

mod patterns;
use patterns::Pattern;

pub(super) struct Signature {
    pub(super) params: Vec<Pattern>,
    pub(super) result: Option<Pattern>,
}

impl Checker {
    pub(in crate::check) fn declare_generic(&mut self, stmt: &Stmt) -> Result<()> {
        let StmtKind::GenericFunction {
            binders,
            ty,
            value,
            exported,
            ..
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
        let header = Span::new(stmt.span.start, body.span.start);
        let signature = self.generic_signature(binders, ty.as_ref(), params, *exported, header)?;
        if let [stmt] = body.stmts.as_slice()
            && let StmtKind::Emit {
                name: None, value, ..
            } = &stmt.kind
            && let Some(name) = value.spelling()
            && let Some(index) = params.iter().position(|p| p.name == name)
            && let Some(expected) = &signature.result
            && !expected.accepts(&signature.params[index])
        {
            return Err(Self::error(
                "E207",
                "parameter cannot initialize the generic result",
                value.span,
            ));
        }
        Err(Diagnostic::unsupported("generic type binders", header))
    }

    pub(self) fn generic_signature(
        &mut self,
        binders: &[Binder],
        result: Option<&TypeExpr>,
        params: &[Param],
        exported: bool,
        header: Span,
    ) -> Result<Signature> {
        let names = Self::binder_names(binders)?;
        if exported && result.is_none() && binders.len() != 1 {
            return Err(Self::error(
                "E214",
                "exported generic function requires a result annotation",
                header,
            ));
        }

        self.construction_root(header, |checker| {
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
            let vars = binders
                .iter()
                .enumerate()
                .map(|(index, binder)| (binder.name.as_str(), Pattern::Param(index)))
                .collect();
            let result = match result {
                Some(ty) => Some(checker.pattern(ty, &vars, &types)?),
                None if binders.len() == 1 => Some(Pattern::Param(0)),
                None => None,
            };
            let params = params
                .iter()
                .map(|param| checker.pattern(&param.ty, &vars, &types))
                .collect::<Result<_>>()?;
            Ok(Signature { params, result })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check::tests::rejects;
    use crate::hir::Type;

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
