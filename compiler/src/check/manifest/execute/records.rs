use super::{
    Constant, Diagnostic, ExprKind, Kind, LocalId, Machine, Node, Result, Stmt, Target, Type,
};

impl Target<'_> {
    pub(super) fn finish(self) -> Result<Node> {
        if let Type::Record { primary, fields } = &self.body.ty {
            if **primary != Type::Null || fields.len() != self.fields.len() {
                return Err(Diagnostic::unsupported(
                    "manifest record with a primary or optional fields",
                    self.span,
                ));
            }
            let kind = if self.body.ty.has_mutable_fields() {
                Kind::Scratch(self.fields)
            } else {
                Kind::Fields(self.fields)
            };
            return Ok(Node::new(kind, self.span));
        }
        let mut node = self.primary.unwrap_or_else(|| {
            Node::new(Kind::Scalar(Constant::Null, Some(Type::Null)), self.span)
        });
        node.span = self.span;
        Ok(node)
    }
}

impl Machine<'_, '_> {
    pub(super) fn store(&mut self, id: LocalId, node: Node) {
        if let Some((target, name)) = self.frame().aliases.get(&id).cloned() {
            let index = self.target(target);
            self.targets[index].fields.insert(name, node.clone());
        }
        self.frame().locals.insert(id, node);
    }

    pub(super) fn output(&mut self, stmt: &Stmt) -> Result<bool> {
        if let Stmt::SlotAlias {
            id,
            target,
            field,
            mutable,
        } = stmt
        {
            if *mutable {
                self.frame().aliases.insert(*id, (*target, field.clone()));
            }
            return Ok(true);
        }
        let Stmt::Emit {
            target,
            field,
            value,
            ..
        } = stmt
        else {
            return Ok(false);
        };
        let Some(name) = field else {
            if let ExprKind::Primary(_) = &value.kind
                && value.ty == Type::Null
            {
                self.eval.budget.charge_all(0, 0, 1)?;
                return Ok(true);
            }
            return Ok(false);
        };
        let missing = || Diagnostic::unsupported("manifest record emission", value.span);
        let node = match &value.kind {
            ExprKind::Local(id) => self.frame().locals.get(id).cloned().ok_or_else(missing)?,
            ExprKind::Field { value: base, .. } => {
                let ExprKind::Local(id) = &base.kind else {
                    return Err(missing());
                };
                let local = self.frame().locals.get(id).ok_or_else(missing)?;
                local
                    .fields("composition")?
                    .get(name)
                    .cloned()
                    .ok_or_else(missing)?
            }
            _ => return Err(missing()),
        };
        let index = self.target(*target);
        self.eval.budget.charge_all(0, 0, 1)?;
        self.targets[index].fields.insert(name.clone(), node);
        Ok(true)
    }
}
