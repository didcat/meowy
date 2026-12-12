use super::{Checker, Result};
use crate::ast::{Binder, Span, TypeExpr};
use crate::diagnostic::Diagnostic;
use std::collections::BTreeSet;

impl Checker {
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

        Err(Diagnostic::unsupported(
            "generic type alias declarations",
            span,
        ))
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
