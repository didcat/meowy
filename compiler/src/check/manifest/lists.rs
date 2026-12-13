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
