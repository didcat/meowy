use super::functions::Pattern;
use super::{Binder, Checker, Diagnostic, Result, Span, Spec, TypeExpr, TypeKind};
use crate::foundation::Capability;
use crate::hir::{FoundationType, Type};
use std::collections::BTreeMap;

pub(super) struct Parameters<'a> {
    pub(self) params: &'a [Binder],
    pub(super) vars: BTreeMap<&'a str, Pattern>,
    pub(super) bounds: Vec<Vec<Capability>>,
}

impl<'a> Parameters<'a> {
    pub(self) fn closed(ty: &TypeExpr, vars: &BTreeMap<&str, Pattern>) -> bool {
        let closed = |ty: &TypeExpr| Self::closed(ty, vars);
        match &ty.kind {
            TypeKind::Name(name) => !vars.contains_key(name.as_str()),
            TypeKind::Apply { name, args } => {
                !vars.contains_key(name.as_str()) && args.iter().all(closed)
            }
            TypeKind::Function { params, result } => params.iter().all(closed) && closed(result),
            TypeKind::Union(items) => items.iter().all(closed),
            TypeKind::Record { primary, fields } => {
                primary.as_deref().is_none_or(closed)
                    && fields.iter().all(|(_, field, _)| closed(field))
            }
            TypeKind::Reference { value, .. } => closed(value),
            TypeKind::List {
                element,
                size: Some(size),
            } => matches!(size.kind, crate::ast::ExprKind::Int(_)) && closed(element),
            _ => false,
        }
    }

    pub(super) fn new(params: &'a [Binder]) -> Result<Self> {
        let mut vars = BTreeMap::new();
        for (index, param) in params.iter().enumerate() {
            if vars
                .insert(param.name.as_str(), Pattern::Param(index))
                .is_some()
            {
                return Err(Checker::error(
                    "E203",
                    format!("duplicate type parameter `{}`", param.name),
                    param.span,
                ));
            }
        }
        Ok(Self {
            params,
            vars,
            bounds: vec![Vec::new(); params.len()],
        })
    }

    pub(super) fn resolve(&mut self, checker: &mut Checker, unsupported: &str) -> Result<()> {
        for (param, bounds) in self.params.iter().zip(&mut self.bounds) {
            for ty in &param.constraints {
                let name = match &ty.kind {
                    TypeKind::Name(name) => name,
                    TypeKind::Apply { name, .. } if Self::closed(ty, &self.vars) => name,
                    _ => return Err(Diagnostic::unsupported(unsupported, ty.span)),
                };
                if !self.vars.contains_key(name.as_str())
                    && let Spec::Capability(bound) = checker.source_spec(ty, true)?
                {
                    if !bounds.contains(&bound) {
                        bounds.push(bound);
                    }
                } else {
                    return Err(Checker::error(
                        "E210",
                        format!("`{name}` is not a capability for `{}`", param.name),
                        ty.span,
                    ));
                }
            }
        }
        Ok(())
    }
}

impl Checker {
    pub(in crate::check::generics) fn require_pointer(
        param: &Binder,
        bounds: &[Capability],
        params: &[Type],
        result: &Type,
        span: Span,
    ) -> Result<()> {
        if bounds.contains(&Capability::Pure) {
            return Err(Checker::error(
                "E210",
                format!(
                    "a function pointer does not preserve core.Pure for `{}`",
                    param.name
                ),
                span,
            ));
        }
        Self::require_signature(param, bounds, params, result, span)
    }

    pub(in crate::check::generics) fn require_signature(
        param: &Binder,
        bounds: &[Capability],
        params: &[Type],
        result: &Type,
        span: Span,
    ) -> Result<()> {
        for bound in bounds {
            if let Capability::Call(call) = bound
                && !call.matches(params, result)
            {
                return Err(Self::error(
                    "E210",
                    format!(
                        "callable for `{}` does not match the exact {} signature",
                        param.name,
                        call.mode.name()
                    ),
                    span,
                ));
            }
        }
        Ok(())
    }
}

impl Pattern {
    pub(in crate::check::generics) fn satisfies(
        &self,
        cap: &Capability,
        bounds: &[Vec<Capability>],
    ) -> bool {
        use Capability::{Call, Copy, Pure, Send, Sync};
        match self {
            Self::Param(index) => bounds[*index].iter().any(|bound| match (bound, cap) {
                (Call(actual), Call(required)) => actual.implies(required),
                _ => bound == cap,
            }),
            _ if matches!(cap, Pure | Call(_)) => false,
            Self::Scalar(ty) if *cap == Copy => ty.is_copy(),
            Self::Scalar(ty) => matches!(
                ty,
                Type::Null
                    | Type::Never
                    | Type::Bool
                    | Type::Int { .. }
                    | Type::Float { .. }
                    | Type::String
                    | Type::Foundation(
                        FoundationType::Allocator
                            | FoundationType::AllocationFailure
                            | FoundationType::OwnedString
                    )
            ),
            Self::Reference(inner, exclusive) => match (cap, exclusive) {
                (Copy, _) => !exclusive,
                (Sync, true) => false,
                (Send, true) => inner.satisfies(&Send, bounds),
                (Sync | Send, false) => inner.satisfies(&Sync, bounds),
                (Pure | Call(_), _) => false,
            },
            Self::List(item, _) => item.satisfies(cap, bounds),
            Self::Union(items) => items.iter().all(|item| item.satisfies(cap, bounds)),
            Self::Record { primary, fields } => {
                primary.satisfies(cap, bounds)
                    && fields.values().all(|(ty, _)| ty.satisfies(cap, bounds))
            }
        }
    }

    pub(in crate::check::generics) fn require(
        &self,
        param: &Binder,
        constraints: &[Capability],
        outer: Option<&Parameters<'_>>,
        span: Span,
    ) -> Result<()> {
        let bounds = outer
            .map(|scope| scope.bounds.as_slice())
            .unwrap_or_default();
        for cap in constraints {
            if !self.satisfies(cap, bounds) {
                let actual = self.describe(outer.map(|scope| scope.params).unwrap_or_default());
                return Err(Checker::error(
                    "E210",
                    format!(
                        "type argument `{actual}` for `{}` must satisfy {}",
                        param.name,
                        cap.name()
                    ),
                    span,
                ));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check::tests::{accepts, rejects};

    const PRELUDE: &str = r#"m:@"memory";t:@"tasks";<Dup<:T:m.Copy>>:<T>;<Move<:T:t.Send>>:<T>;<Share<:T:t.Sync>>:<T>;"#;

    #[test]
    pub(crate) fn callable_types_resolve_through_the_correct_module_and_signature_identity() {
        let prelude = r#"c:@"core";a:c;<Unary>:<(int32)->int32>;<Read>:<a.Call<Unary>>;<Edit>:<c.CallMut<Unary>>;<Once>:<c.CallOnce<Unary>>;"#;
        for body in [
            "<A<:F:Read>>:<int32>;<N>:<A<(int32)->int32>>",
            "<A<:F:Edit>>:<int32>;<B<:G:Read>>:<A<G>>",
            "<A<:F:Once>>:<int32>;<B<:G:Edit>>:<A<G>>",
            "<A<:F:Once>>:<int32>;<B<:G:Read>>:<A<G>>",
            "<A<:F:Read>>:<int32>;{a:1;<N>:<A<Unary>>}",
            "<A<:F:c.Call<Unary>> >:<int32>;<N>:<A<Unary>>",
            "<A<:F:c.CallOnce<(int32)->int32>>>:<int32>;<B<:G:a.Call<Unary>>>:<A<G>>",
        ] {
            accepts(&format!("{prelude}{body}"));
        }
        for (body, code) in [
            ("<A>:<c.Call>", "E212"),
            ("<A>:<a.Call<int32>>", "E212"),
            ("<A<:F:c.Call<int32>>>:<F>", "E212"),
            (
                "<A<:F:c.Call<Unary>&c.Pure>>:<int32>;<N>:<A<Unary>>",
                "E210",
            ),
            (
                "<A<:F:c.CallMut<Unary>>>:<int32>;<N>:<A<(uint8)->int32>>",
                "E210",
            ),
            ("<X>:<int32>;<A<:X,:F:c.Call<(X)->int32>>>:<X>", "B001"),
            ("{c:1;<A<:F:c.Call<Unary>>>:<F>}", "E202"),
            ("<A>:<c.Call<Unary,Unary>>", "E212"),
            ("{c:1;<A>:<c.Call<Unary>>}", "E202"),
            ("<A<:F:Read>>:<int32>;<N>:<A<int32>>", "E210"),
            ("<A<:F:Read>>:<int32>;<N>:<A<(int8)->int32>>", "E210"),
            ("<A<:F:Read>>:<int32>;<N>:<A<(int32)->int16>>", "E210"),
            ("<A<:F:Read>>:<int32>;<N>:<A<()->int32>>", "E210"),
            ("<A<:F:Read>>:<int32>;<B<:G:Edit>>:<A<G>>", "E210"),
            ("<A<:F:Edit>>:<int32>;<B<:G:Once>>:<A<G>>", "E210"),
            (
                "<Other>:<c.Call<()->int32>>;<A<:F:Once>>:<int32>;<B<:G:Other>>:<A<G>>",
                "E210",
            ),
        ] {
            rejects(&format!("{prelude}{body}"), code);
        }
    }

    #[test]
    pub(crate) fn concrete_alias_bounds_include_every_constituent_and_erased_input() {
        for body in [
            "<N>:<Dup<&int32>>",
            "<N>:<Move<&!int32>>",
            "<N>:<Share<int8[3]>>",
            "<N>:<Dup<(int32)->int32>>",
            "<N>:<Share<{a<m.Allocator>;b<m.AllocationFailure>}>>",
            "<Env<:K:m.Copy&t.Send,:V:t.Sync>>:<{k<K>;v<V>}>;e<Env<uint8,string>>:{->k:7;->v:\"ok\"}",
            "<Unused<:K:m.Copy,:V>>:<K>;x<Unused<uint8,&!int32>>:7",
        ] {
            accepts(&format!("{PRELUDE}{body}"));
        }
        for (body, failed) in [
            ("<N>:<Dup<&!int32>>", "memory.Copy"),
            ("<N>:<Share<&!int32>>", "tasks.Sync"),
            ("<N>:<Dup<{-><&!int32>;tag<boolean>}>>", "memory.Copy"),
            ("<N>:<Share<{key<int8>;value<&!int32>}>>", "tasks.Sync"),
            ("<Maybe>:<&!int32><null>;<N>:<Dup<Maybe>>", "memory.Copy"),
            (
                "<Unused<:T:m.Copy>>:<int32>;<N>:<Unused<&!int32>>",
                "memory.Copy",
            ),
            ("s:@\"strings\";<N>:<Dup<s.Owned>>", "memory.Copy"),
            (
                "<Both<:T:t.Send&t.Sync>>:<int32>;<N>:<Both<&!int32>>",
                "tasks.Sync",
            ),
        ] {
            let source = format!("{PRELUDE}{body}");
            let error = crate::compile(&source).unwrap_err().remove(0);
            assert_eq!(error.code, "E210", "{source}");
            assert!(error.message.contains(failed), "{error:?}");
            assert!(error.message.contains("`T`"), "{error:?}");
            assert!(error.span.start >= PRELUDE.len() && error.span.end <= source.len());
        }
    }

    #[test]
    pub(crate) fn constraints_resolve_at_declaration_and_follow_nested_structural_obligations() {
        for body in [
            "<Outer<:X:t.Sync>>:<Move<&X>>;<N>:<Outer<int32>>",
            "<Outer<:X:t.Send>>:<Move<&!X>>;<N>:<Outer<int32>>",
            "<Outer<:X>>:<Dup<&X>>",
            "<Outer<:X:m.Copy>>:<Dup<{x<X>;ok<boolean>}>>",
            "<Outer<:X:m.Copy>>:<Dup<X[3]>>",
            "<Clone>:<m.Copy>;Clone:1;<Outer<:X:Clone>>:<Dup<X>>;{<Clone>:<int32>;<N>:<Outer<uint8>>}",
            "<Outer<:X:m.Copy>>:<Dup<Move<int32>>>",
        ] {
            accepts(&format!("{PRELUDE}{body}"));
        }
        for (body, code) in [
            ("<Outer<:X:t.Send>>:<Move<&X>>", "E210"),
            ("<Outer<:X:t.Send>>:<Share<X>>", "E210"),
            ("<Outer<:K:m.Copy,:V>>:<Dup<V>>", "E210"),
            ("<Outer<:K:m.Copy,:V>>:<Dup<{-><V>;key<K>}>>", "E210"),
            ("<Outer<:K:m.Copy,:V>>:<Dup<V[3]>>", "E210"),
            ("<Outer<:X>>:<Dup<Move<X>>>", "E210"),
            ("<Clone>:<int32>;<Outer<:X:Clone>>:<X>", "E210"),
            ("<Clone>:<m.Copy>;<Outer<:Clone,:X:Clone>>:<X>", "E210"),
            ("<Outer<:X:Missing>>:<X>", "E202"),
            ("<Outer<:X:Missing,:X>>:<X>", "E203"),
            ("<N>:<Dup<m.Copy>>", "E212"),
            ("f<:T><Dup<T>>:(x<T>){->x}", "E210"),
        ] {
            rejects(&format!("{PRELUDE}{body}"), code);
        }
    }

    #[test]
    pub(crate) fn shared_views_require_sync_for_both_transfer_modes() {
        let exclusive = Pattern::Reference(Box::new(Pattern::Scalar(Type::Bool)), true);
        let shared = Pattern::Reference(Box::new(exclusive), false);
        assert!(shared.satisfies(&Capability::Copy, &[]));
        assert!(!shared.satisfies(&Capability::Send, &[]));
        assert!(!shared.satisfies(&Capability::Sync, &[]));
    }

    #[test]
    pub(crate) fn purity_is_a_resolved_capability_that_plain_data_and_pointers_lack() {
        let prelude = r#"c:@"core";alias:c;<Effect>:<alias.Pure>;<Fn>:<(int32)->int32>;"#;
        accepts(&format!(
            "{prelude}<Only<:X:Effect>>:<int32>;<Also<:Y:c.Pure>>:<Only<Y>>"
        ));
        for (body, code) in [
            ("<Only<:X:Effect>>:<int32>;<Y>:<Only<int32>>", "E210"),
            ("<Only<:X:Effect>>:<int32>;<Y>:<Only<Fn>>", "E210"),
            ("<Only<:X:Effect>>:<int32>;<Y>:<Only<{x<int32>}>>", "E210"),
            ("f<:X:Effect>:(x<X>){->x};v:f(1)", "E210"),
            ("f<:X:Effect><int32>:(x<int32>){->x};v:f<Fn>(1)", "E210"),
            ("<Erase<:X>>:<int32>;<Y>:<Erase<Effect>>", "E212"),
            ("{c:1;<Fake>:<c.Pure>}", "E202"),
            ("{<Effect>:<int8>;<Only<:X:Effect>>:<X>}", "E210"),
        ] {
            rejects(&format!("{prelude}{body}"), code);
        }
    }
}
