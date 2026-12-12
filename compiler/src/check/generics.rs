use super::{Checker, Result, Spec, type_values::MAX_DEPTH};
use crate::ast::{Binder, ExprKind, Span, TypeExpr, TypeKind};
use crate::diagnostic::Diagnostic;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

mod applications;
mod functions;
mod hints;

pub(super) use functions::Function;
pub(super) use hints::{CallHint, TypeHint};

pub(crate) struct Alias {
    pub(super) params: Vec<Binder>,
    pub(self) body: TypeExpr,
    pub(self) types: BTreeMap<String, Spec>,
    pub(self) depth: usize,
    pub(self) hint: Option<TypeHint>,
}

impl Alias {
    pub(super) fn arity(&self, name: &str, count: usize, span: Span) -> Result<()> {
        if self.params.len() != count {
            return Err(Checker::error(
                "E212",
                format!(
                    "type argument count mismatch for `{name}`, expected {}, found {count}",
                    self.params.len()
                ),
                span,
            ));
        }
        Ok(())
    }
}

impl Checker {
    pub(self) fn binder_names(params: &[Binder]) -> Result<BTreeSet<&str>> {
        let mut names = BTreeSet::new();
        for param in params {
            if !names.insert(param.name.as_str()) {
                return Err(Self::error(
                    "E203",
                    format!("duplicate type parameter `{}`", param.name),
                    param.span,
                ));
            }
        }
        Ok(names)
    }

    pub(super) fn declare_alias(
        &mut self,
        name: &str,
        params: &[Binder],
        ty: &TypeExpr,
        exported: bool,
        span: Span,
    ) -> Result<()> {
        if params.is_empty() {
            return self.declare_type(name, ty, exported, span);
        }

        if let Some(bound) = params.iter().flat_map(|param| &param.constraints).next() {
            return Err(Diagnostic::unsupported(
                "generic type constraints",
                bound.span,
            ));
        }
        let names = Self::binder_names(params)?;
        self.construction_root(ty.span, |checker| {
            checker.declare_type_with(name, exported, span, |checker| {
                let mut template = Alias {
                    params: params.to_vec(),
                    body: ty.clone(),
                    types: BTreeMap::new(),
                    depth: 1,
                    hint: None,
                };
                checker.alias_body(&template.body, &names, &mut template.types, false)?;
                template.hint = TypeHint::resolve(params, ty, |name| {
                    TypeHint::from_spec(template.types.get(name)?)
                });
                template.depth = template
                    .types
                    .values()
                    .filter_map(|ty| match ty {
                        Spec::Generic(alias) => Some(alias.depth),
                        _ => None,
                    })
                    .max()
                    .unwrap_or(0)
                    + 1;
                if template.depth > MAX_DEPTH {
                    return Err(Diagnostic::unsupported(
                        "generic alias nesting budget exhausted",
                        span,
                    ));
                }
                if let Some(model) = &mut checker.documentation {
                    model.record_generic(name, params, ty, span)?;
                }
                Ok(Spec::Generic(Arc::new(template)))
            })
        })
    }

    pub(self) fn alias_body(
        &mut self,
        ty: &TypeExpr,
        params: &BTreeSet<&str>,
        types: &mut BTreeMap<String, Spec>,
        storage: bool,
    ) -> Result<()> {
        if !self.flow.spend(1) {
            return Err(Diagnostic::unsupported(
                "generic alias definition budget exhausted",
                ty.span,
            ));
        }
        self.type_work.as_mut().unwrap().logical.charge(1, 1)?;
        match &ty.kind {
            TypeKind::Name(name) if params.contains(name.as_str()) => (),
            TypeKind::Name(name) => {
                let spec = self.named_spec(name, ty.span)?;
                if let Spec::Generic(alias) = &spec {
                    alias.arity(name, 0, ty.span)?;
                }
                let spec = if storage {
                    Spec::Data(self.spec_type(spec, ty.span)?)
                } else {
                    spec
                };
                Self::charge_spec(&spec, &mut self.flow, ty.span)?;
                types.insert(name.clone(), spec);
            }
            TypeKind::Apply { name, args } => {
                if params.contains(name.as_str()) {
                    return Err(Self::error(
                        "E212",
                        format!("type parameter `{name}` takes no arguments"),
                        ty.span,
                    ));
                }
                let alias = self.generic_alias(name, args.len(), ty.span)?;
                types.insert(name.clone(), Spec::Generic(alias));
                for arg in args {
                    self.alias_body(arg, params, types, false)?;
                }
            }
            TypeKind::Union(members) => {
                for member in members {
                    self.alias_body(member, params, types, true)?;
                }
            }
            TypeKind::Record { primary, fields } => {
                if let Some(primary) = primary {
                    self.alias_body(primary, params, types, true)?;
                }
                let mut names = BTreeSet::new();
                for (name, field, _) in fields {
                    self.alias_body(field, params, types, true)?;
                    if !names.insert(name) {
                        return Err(Self::error(
                            "E206",
                            format!("duplicate record field `{name}`"),
                            ty.span,
                        ));
                    }
                }
            }
            TypeKind::Reference { value, .. } => self.alias_body(value, params, types, true)?,
            TypeKind::List {
                element,
                size: Some(size),
            } => {
                self.alias_body(element, params, types, true)?;
                if !matches!(size.kind, ExprKind::Int(_)) || self.numeric_name(size).is_some() {
                    return Err(Diagnostic::unsupported(
                        "nonliteral generic alias extents",
                        size.span,
                    ));
                }
                self.list_extent(size)?;
            }
            _ => return Err(Diagnostic::unsupported("generic alias body", ty.span)),
        }
        Ok(())
    }

    pub(super) fn generic_alias(
        &mut self,
        name: &str,
        count: usize,
        span: Span,
    ) -> Result<Arc<Alias>> {
        let Spec::Generic(alias) = self.named_spec(name, span)? else {
            return Err(Self::error(
                "E212",
                format!("type `{name}` takes no arguments"),
                span,
            ));
        };
        alias.arity(name, count, span)?;
        Ok(alias)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    pub(crate) fn duplicate_type_parameters_reject_the_repeated_name_before_the_body() {
        for source in [
            "<A<:T,:T>>:<Missing>",
            "-> <A<:T, :V, :T>> : <Missing>",
            "<Result>:{<A<:T,:T>>:<Missing>;-><uint8>}",
            "f:(){<A<:T, :V, :T>>:<int32>}",
        ] {
            let error = crate::compile(source).unwrap_err().remove(0);
            let start = source.rfind(":T").unwrap() + 1;
            assert_eq!(error.code, "E203", "{source}: {error:?}");
            assert_eq!(error.span, Span::new(start, start + 1));
        }
    }

    #[test]
    pub(crate) fn generic_alias_declarations_resolve_free_types_and_bind_parameters_lexically() {
        let source = "<T>:<string>;<Key>:<uint16>;<Entry<:T>>:<{key<Key>;value<T>}>;<Entries<:X>>:<Entry<X>[3]>";
        let program = crate::compile(source).unwrap();
        assert!(
            program.functions.is_empty()
                && program.locals.is_empty()
                && program.body.stmts.is_empty()
        );
        let mut checker = Checker::new();
        for stmt in crate::parser::parse(source).unwrap().stmts {
            checker.stmt(&stmt).unwrap();
        }
        let Spec::Generic(entry) = checker.named_spec("Entry", Span::default()).unwrap() else {
            panic!()
        };
        assert_eq!(entry.params[0].name, "T");
        assert!(matches!(entry.body.kind, TypeKind::Record { .. }));
        assert!(entry.types.contains_key("Key") && !entry.types.contains_key("T"));
        assert!(checker.type_work.is_none());
    }

    #[test]
    pub(crate) fn generic_alias_declarations_check_unused_bodies_and_arity() {
        for (source, code) in [
            ("<A<:T>>:<Missing>", "E202"),
            ("<A<:T>>:<{x<T>;x<int32>}>", "E206"),
            ("<A<:T>>:<{x<Type>;value<T>}>", "E211"),
            ("<A<:T>>:<{-><Type>;value<T>}>", "E211"),
            ("<A<:T>>:<T><Type>", "E211"),
            ("<A<:T>>:<Type[3]>", "E211"),
            ("<A<:T>>:<&Type>", "E211"),
            ("p:@\"proof\";<A<:T>>:<{x<p.Result>;value<T>}>", "E223"),
            ("<A<:T>>:<T>;<A>:<uint8>", "E203"),
            ("<A>:<uint8>;<A<:T>>:<T>", "E203"),
            ("<A<:T>>:<T>;v<A>:7", "E212"),
            ("<A<:T>>:<T>;<B<:U>>:<A<U,U>>", "E212"),
            ("<A<:T>>:<T<int8>>", "E212"),
            ("<A<:T>>:<T>;v<T>:7", "E202"),
        ] {
            let error = crate::compile(source).unwrap_err().remove(0);
            assert_eq!(error.code, code, "{source}: {error:?}");
        }
    }

    #[test]
    pub(crate) fn rejected_type_parameters_publish_no_alias_or_export() {
        let parsed = crate::parser::parse("-><A<:K,:K>>:<int32>").unwrap();
        let mut checker = Checker::new();
        let error = checker.block(&parsed, None, None).unwrap_err();
        assert_eq!(error.code, "E203");
        assert!(!checker.module.types.contains_key("A"));
        assert!(
            checker
                .scopes
                .iter()
                .all(|scope| !scope.types.contains_key("A"))
        );
        assert!(checker.type_work.is_none());
    }
}
