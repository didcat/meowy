use super::{Checker, Constant, Diagnostic, Evaluation, Kind, List, Node, Result, Span, Type};

impl Node {
    pub(super) fn size(&self, span: Span) -> Result<Node> {
        let len = match self.kind.as_ref() {
            Kind::List(list) => list.items.len(),
            Kind::Scalar(Constant::String(text), _) => text.len(),
            _ => {
                return Err(Checker::error(
                    "E201",
                    "size requires a list or string",
                    span,
                ));
            }
        };
        let ty = Checker::primitive("usize").expect("target usize");
        Ok(Node::new(
            Kind::Scalar(Constant::Int(len as i128), Some(ty)),
            span,
        ))
    }
}

impl Evaluation {
    pub(super) fn element(
        &mut self,
        collection: &Node,
        position: &Node,
        own: bool,
        span: Span,
    ) -> Result<Node> {
        let items = collection.list("indexed manifest value")?;
        let n = match position.kind.as_ref() {
            Kind::Scalar(Constant::Int(n), _) => *n,
            Kind::Scalar(Constant::String(_), _) => {
                return Err(Diagnostic::unsupported(
                    "named-list alias lookup",
                    position.span,
                ));
            }
            _ => {
                return Err(Checker::error(
                    "E222",
                    "list positions require an integer",
                    position.span,
                ));
            }
        };
        let offset = Checker::list_offset(n, Some(items.len()), items.len(), position.span)?;
        self.read(items[offset].clone(), own, span)
    }

    pub(super) fn append(&mut self, base: Node, item: Node, ty: &Type, span: Span) -> Result<Node> {
        let Type::List { capacity, .. } = ty else {
            return Err(Diagnostic::unsupported("manifest append type", span));
        };
        let items = base.list("list.add")?;
        if items.len() >= *capacity {
            return Err(Checker::error(
                "E103",
                format!("list is full at capacity {capacity}"),
                span,
            ));
        }
        self.budget.charge_all(0, 0, 1)?;
        let mut items = items.to_vec();
        items.push(item);
        let list = List {
            items,
            ty: Some(ty.clone()),
        };
        Ok(Node::new(Kind::List(list), span))
    }
}

impl Node {
    pub(super) fn check_type(&self, expected: &Type) -> Result<()> {
        let mismatch = || {
            Checker::error(
                "E207",
                format!("expected manifest value of type {expected:?}"),
                self.span,
            )
        };
        match (self.kind.as_ref(), expected) {
            (Kind::List(list), Type::List { element, capacity }) => {
                if let Some(ty) = &list.ty {
                    if ty != expected {
                        return Err(mismatch());
                    }
                } else {
                    if list.items.len() != *capacity || list.items.is_empty() {
                        return Err(mismatch());
                    }
                    for item in &list.items {
                        item.check_type(element)?;
                    }
                }
            }
            (Kind::Scalar(_, _), _) => {
                Checker::expected_value(self.scalar()?, expected, self.span)?;
            }
            _ => return Err(mismatch()),
        }
        Ok(())
    }
}

impl Evaluation {
    pub(super) fn list_value(
        &mut self,
        values: &[super::Expr],
        expected: Option<&Type>,
        span: Span,
    ) -> Result<Kind> {
        let inferred = if expected.is_none() && !self.facade {
            self.checker.list_hint(values).filter(|ty| {
                matches!(ty, Type::List { element, .. }
                    if matches!(**element, Type::Int { .. } | Type::Float { .. }))
            })
        } else {
            None
        };
        let ty = expected.or(inferred.as_ref());
        let element = if let Some(Type::List { element, capacity }) = ty {
            if values.len() > *capacity {
                return Err(Checker::error(
                    "E103",
                    format!(
                        "list has {} elements but capacity is {capacity}",
                        values.len()
                    ),
                    span,
                ));
            }
            Some(element.as_ref())
        } else {
            None
        };
        let mut items = Vec::with_capacity(values.len());
        for value in values {
            let item = if let Some(element) = element {
                self.typed(value, element)?
            } else {
                self.value(value, true)?
            };
            items.push(item);
            self.budget.charge_all(0, 0, 1)?;
        }
        Ok(Kind::List(List {
            items,
            ty: ty.filter(|ty| matches!(ty, Type::List { .. })).cloned(),
        }))
    }
}
