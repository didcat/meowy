use super::{Binder, Spec, TypeExpr, TypeKind};
use crate::hir::Type;

#[derive(Clone)]
pub(in crate::check) struct TypeHint {
    arity: usize,
    source: Source,
}

#[derive(Clone)]
enum Source {
    Argument(usize),
    Known(Type),
}

impl TypeHint {
    pub(in crate::check) fn from_spec(spec: &Spec) -> Option<Self> {
        match spec {
            Spec::Generic(alias) => alias.hint.clone(),
            Spec::Data(ty) => Some(Self {
                arity: 0,
                source: Source::Known(ty.clone()),
            }),
            _ => None,
        }
    }

    pub(in crate::check) fn resolve(
        params: &[Binder],
        mut ty: &TypeExpr,
        lookup: impl Fn(&str) -> Option<Self>,
    ) -> Option<Self> {
        let source = loop {
            let (name, args) = match &ty.kind {
                TypeKind::Record {
                    primary: Some(primary),
                    ..
                } => {
                    ty = primary;
                    continue;
                }
                TypeKind::Name(name) => (name, &[][..]),
                TypeKind::Apply { name, args } => (name, args.as_slice()),
                _ => return None,
            };
            if let Some(index) = params.iter().position(|param| param.name == *name) {
                if !args.is_empty() {
                    return None;
                }
                break Source::Argument(index);
            }
            let hint = lookup(name)?;
            if hint.arity != args.len() {
                return None;
            }
            match hint.source {
                Source::Argument(index) => ty = args.get(index)?,
                source => break source,
            }
        };
        Some(Self {
            arity: params.len(),
            source,
        })
    }

    pub(in crate::check) fn data(self) -> Option<Type> {
        match self.source {
            Source::Known(ty) if self.arity == 0 => Some(ty),
            _ => None,
        }
    }
}
