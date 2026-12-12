use super::{Model, Result};
use crate::ast::{Binder, ExprKind, Param, Span, TypeExpr, TypeKind};

impl Model {
    pub(crate) fn record_template(
        &mut self,
        binders: &[Binder],
        params: &[Param],
        result: Option<&TypeExpr>,
        inferred: &str,
        span: Span,
    ) -> Result<()> {
        let result = if let Some(ty) = result {
            bracket(ty, &self.template_type(ty)?)
        } else if inferred.starts_with('<') {
            inferred.into()
        } else {
            format!("<{inferred}>")
        };
        let mut args = Vec::new();
        for param in params {
            let ty = self.template_type(&param.ty)?;
            args.push(format!("{} {}", param.name, bracket(&param.ty, &ty)));
            self.types.insert(param.ty.span.start, ty);
        }
        let signature = format!(
            "<{}>{result} : ({})",
            binder_names(binders),
            args.join(", ")
        );
        self.spend(signature.len() + 1)?;
        self.types.insert(span.start, signature);
        Ok(())
    }

    pub(crate) fn record_generic(
        &mut self,
        name: &str,
        params: &[Binder],
        body: &TypeExpr,
        span: Span,
    ) -> Result<()> {
        let params = binder_names(params);
        let ty = self.template_type(body)?;
        let signature = format!("<{name}<{params}>> : {}", bracket(body, &ty));
        self.spend(signature.len() + 1)?;
        self.types.insert(span.start, signature);
        Ok(())
    }

    pub(self) fn template_type(&mut self, ty: &TypeExpr) -> Result<String> {
        let text = match &ty.kind {
            TypeKind::Name(name) => name.clone(),
            TypeKind::Apply { name, args } => {
                let args = args
                    .iter()
                    .map(|arg| self.template_type(arg))
                    .collect::<Result<Vec<_>>>()?;
                format!("{name}<{}>", args.join(", "))
            }
            TypeKind::Union(members) => {
                let mut text = String::new();
                for member in members {
                    let name = self.template_type(member)?;
                    text.push_str(&bracket(member, &name));
                }
                text
            }
            TypeKind::List {
                element,
                size: Some(size),
            } => {
                let ExprKind::Int(count) = &size.kind else {
                    return Err(Self::budget(size.span));
                };
                format!("{}[{}]", self.template_type(element)?, count.as_str())
            }
            TypeKind::Reference { value, mutable } => {
                let mode = if *mutable { "&!" } else { "&" };
                format!("{mode}{}", self.template_type(value)?)
            }
            TypeKind::Record { primary, fields } => {
                let mut parts = Vec::new();
                if let Some(primary) = primary {
                    let text = self.template_type(primary)?;
                    parts.push(format!("-> {}", bracket(primary, &text)));
                }
                for (name, field, mutable) in fields {
                    let text = self.template_type(field)?;
                    let mode = if *mutable { " :=" } else { "" };
                    parts.push(format!("{name} {}{mode}", bracket(field, &text)));
                    self.types.insert(field.span.start, text);
                }
                format!("{{ {} }}", parts.join("; "))
            }
            _ => return Err(Self::budget(ty.span)),
        };
        self.spend(text.len() + 1)?;
        Ok(text)
    }
}

fn binder_names(params: &[Binder]) -> String {
    params
        .iter()
        .map(|param| format!(":{}", param.name))
        .collect::<Vec<_>>()
        .join(", ")
}

fn bracket(ty: &TypeExpr, text: &str) -> String {
    if matches!(ty.kind, TypeKind::Union(_)) {
        text.into()
    } else {
        format!("<{text}>")
    }
}
