use super::{Binder, Spec, TypeExpr, TypeKind};
use crate::ast::Param;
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

#[derive(Clone)]
pub(in crate::check) struct CallHint {
    result: TypeHint,
    params: usize,
    inputs: Vec<usize>,
}

impl CallHint {
    pub(in crate::check) fn new(
        binders: &[Binder],
        params: &[Param],
        ty: Option<&TypeExpr>,
        lookup: impl Fn(&str) -> Option<TypeHint>,
    ) -> Option<Self> {
        let result = match ty {
            Some(ty) => TypeHint::resolve(binders, ty, lookup)?,
            None if binders.len() == 1 => TypeHint {
                arity: 1,
                source: Source::Argument(0),
            },
            None => return None,
        };
        let mut inputs = Vec::new();
        if let Source::Argument(index) = result.source {
            for (position, param) in params.iter().enumerate() {
                if let TypeKind::Name(name) = &param.ty.kind
                    && *name == binders[index].name
                {
                    inputs.push(position);
                }
            }
        }
        Some(Self {
            result,
            params: params.len(),
            inputs,
        })
    }

    pub(in crate::check) fn primary(
        &self,
        args: usize,
        types: Option<&[TypeExpr]>,
        explicit: impl Fn(&TypeExpr) -> Option<Type>,
        inferred: impl Fn(usize) -> Option<Type>,
    ) -> Option<Type> {
        if self.params != args || types.is_some_and(|types| self.result.arity != types.len()) {
            return None;
        }
        match &self.result.source {
            Source::Known(ty) => Some(ty.clone()),
            Source::Argument(index) => {
                if let Some(types) = types {
                    return explicit(&types[*index]);
                }
                let mut result = None;
                for ty in self.inputs.iter().copied().filter_map(inferred) {
                    if result.as_ref().is_some_and(|prior| prior != &ty) {
                        return None;
                    }
                    result = Some(ty);
                }
                result
            }
        }
    }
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
