use super::{BTreeMap, Checker, Result, Span, Spec, TypeExpr};
use crate::ast::TypeKind;
use crate::check::type_values::{MAX_DEPTH, Work};
use crate::hir::Type;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(in crate::check::generics) enum Pattern {
    Param(usize),
    Scalar(Type),
    Reference(Box<Self>, bool),
    List(Box<Self>, usize),
    Record {
        primary: Box<Self>,
        fields: BTreeMap<String, (Self, bool)>,
    },
    Union(Vec<Self>),
}

impl Pattern {
    pub(in crate::check::generics) fn concrete(ty: &Type) -> Self {
        match ty {
            Type::Reference(value) | Type::Exclusive(value) => Self::Reference(
                Box::new(Self::concrete(value)),
                matches!(ty, Type::Exclusive(_)),
            ),
            Type::List { element, capacity } => {
                Self::List(Box::new(Self::concrete(element)), *capacity)
            }
            Type::Record { primary, fields } => Self::Record {
                primary: Box::new(Self::concrete(primary)),
                fields: fields
                    .iter()
                    .map(|field| {
                        (
                            field.name.clone(),
                            (Self::concrete(&field.ty), field.mutable),
                        )
                    })
                    .collect(),
            },
            Type::Union(members) => Self::union(members.iter().map(Self::concrete)),
            _ => Self::Scalar(ty.clone()),
        }
    }

    pub(super) fn union(types: impl IntoIterator<Item = Self>) -> Self {
        let mut members = Vec::new();
        for ty in types {
            match ty {
                Self::Union(inner) => members.extend(inner),
                Self::Scalar(Type::Never) => (),
                other => members.push(other),
            }
        }
        members.sort();
        members.dedup();
        match members.len() {
            0 => Self::Scalar(Type::Never),
            1 => members.pop().unwrap(),
            _ => Self::Union(members),
        }
    }

    pub(super) fn accepts(&self, actual: &Self) -> bool {
        match (self, actual) {
            (_, Self::Scalar(Type::Never)) => true,
            (_, Self::Union(members)) => members.iter().all(|ty| self.accepts(ty)),
            (Self::Union(members), _) => members.contains(actual),
            _ => self == actual,
        }
    }

    pub(super) fn copy_for(&self, work: &mut Work, span: Span) -> Result<Self> {
        let mut pending = vec![(self, 0)];
        while let Some((pattern, depth)) = pending.pop() {
            if depth >= MAX_DEPTH {
                return Err(Work::budget(span));
            }
            work.visit_node(span, false)?;
            let next = depth + 1;
            match pattern {
                Self::Reference(value, _) | Self::List(value, _) => pending.push((value, next)),
                Self::Record { primary, fields } => {
                    pending.push((primary, next));
                    pending.extend(fields.values().map(|(field, _)| (field, next)));
                }
                Self::Union(members) => pending.extend(members.iter().map(|ty| (ty, next))),
                _ => (),
            }
        }
        Ok(self.clone())
    }
}

impl Checker {
    pub(in crate::check::generics) fn pattern(
        &mut self,
        ty: &TypeExpr,
        vars: &BTreeMap<&str, Pattern>,
        types: &BTreeMap<String, Spec>,
    ) -> Result<Pattern> {
        self.type_work.as_mut().unwrap().enter(ty.span)?;
        let result = self.pattern_inner(ty, vars, types);
        self.type_work.as_mut().unwrap().depth -= 1;
        result
    }

    pub(self) fn pattern_inner(
        &mut self,
        ty: &TypeExpr,
        vars: &BTreeMap<&str, Pattern>,
        types: &BTreeMap<String, Spec>,
    ) -> Result<Pattern> {
        match &ty.kind {
            TypeKind::Name(name) => {
                let work = self.type_work.as_mut().unwrap();
                if let Some(param) = vars.get(name.as_str()) {
                    return param.copy_for(work, ty.span);
                }
                let Some(Spec::Data(data)) = types.get(name) else {
                    return Err(Self::error(
                        "E212",
                        "expected a concrete data type",
                        ty.span,
                    ));
                };
                work.visit_type(data, ty.span, false)?;
                Ok(Pattern::concrete(data))
            }
            TypeKind::Apply { name, args } => {
                let Some(Spec::Generic(alias)) = types.get(name) else {
                    return Err(Self::error("E212", "expected a generic alias", ty.span));
                };
                let mut values = BTreeMap::new();
                for (param, arg) in alias.params.iter().zip(args) {
                    values.insert(param.name.as_str(), self.pattern(arg, vars, types)?);
                }
                self.pattern(&alias.body, &values, &alias.types)
            }
            TypeKind::Reference { value, mutable } => Ok(Pattern::Reference(
                Box::new(self.pattern(value, vars, types)?),
                *mutable,
            )),
            TypeKind::List {
                element,
                size: Some(size),
            } => {
                let item = self.pattern(element, vars, types)?;
                let crate::ast::ExprKind::Int(text) = &size.kind else {
                    return Err(crate::diagnostic::Diagnostic::unsupported(
                        "symbolic list extent",
                        size.span,
                    ));
                };
                let count = self.integer(text, false, None, size.span)?;
                let crate::hir::ExprKind::Int(capacity) = count.kind else {
                    unreachable!("checked integer literal")
                };
                Ok(Pattern::List(Box::new(item), capacity as usize))
            }
            TypeKind::Union(members) => {
                let members = members
                    .iter()
                    .map(|ty| self.pattern(ty, vars, types))
                    .collect::<Result<Vec<_>>>()?;
                Ok(Pattern::union(members))
            }
            TypeKind::Record { primary, fields } => {
                let primary = match primary {
                    Some(ty) => self.pattern(ty, vars, types)?,
                    None => Pattern::Scalar(Type::Null),
                };
                let mut slots = BTreeMap::new();
                for (name, ty, mutable) in fields {
                    slots.insert(name.clone(), (self.pattern(ty, vars, types)?, *mutable));
                }
                Ok(Pattern::Record {
                    primary: Box::new(primary),
                    fields: slots,
                })
            }
            _ => Err(crate::diagnostic::Diagnostic::unsupported(
                "generic function parameter type",
                ty.span,
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::check::tests::rejects;

    #[test]
    pub(crate) fn generic_signatures_reject_incompatible_returns_without_specialization() {
        for source in [
            "bad<:T>:(x<int32>){->x}",
            "bad<:A,:B><A>:(x<B>){->x}",
            "bad<:T><T>:(x<T><null>){->x}",
            "bad<:T><&T>:(x<T>){->x}",
            "bad<:T><T[1]>:(x<T[2]>){->x}",
            "<Two<:T>>:<T[2]>;2:1;bad<:T><Two<T>>:(x<T[1]>){->x}",
            "<Pair<:A,:B>>:<{a<A>;b<B>}>;bad<:T,:U><Pair<U,T>>:(x<Pair<T,U>>){->x}",
        ] {
            rejects(source, "E207");
        }
    }
}
