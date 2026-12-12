use super::{
    SequenceSource,
    edges::{Edge, Port, Route},
};
use crate::{
    ast::Span,
    check::{Checker, Result},
    diagnostic::Diagnostic,
    hir,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Plan {
    pub(crate) primary: [bool; 2],
    pub(crate) normal: [bool; 2],
    pub(crate) checked: bool,
    pub(crate) equality: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Binary {
    pub(crate) owner: usize,
    pub(crate) inputs: [hir::PointId; 2],
    pub(crate) op: String,
    pub(crate) plan: Plan,
    pub(crate) types: types::Types,
    pub(crate) fields: [Option<usize>; 2],
    pub(crate) control: bool,
    pub(crate) span: Span,
    pub(crate) edges: Vec<Edge>,
}

impl Binary {
    pub(crate) fn valid_fields(
        types: types::Types,
        primary: [bool; 2],
        fields: [Option<usize>; 2],
    ) -> bool {
        fields.into_iter().enumerate().all(|(step, fields)| {
            fields.is_none_or(|fields| {
                primary[step]
                    && matches!(types.inputs[step], types::Class::SharedScalar(_))
                    && fields < super::bodies::layout::MAX_SLOTS
            })
        })
    }
}

impl Checker {
    pub(crate) fn binary_operation(
        &mut self,
        id: hir::PointId,
        inputs: [hir::PointId; 2],
        plan: Plan,
        value: &hir::Expr,
        span: Span,
    ) -> Result<()> {
        let budget = || Diagnostic::unsupported("proof binary-operation budget exhausted", span);
        let invalid = || Diagnostic::unsupported("proof binary-operation identity mismatch", span);
        if !self
            .flow
            .spend(self.binaries.len().checked_ilog2().unwrap_or(0) as usize * 2 + 12)
        {
            return Err(budget());
        }
        let hir::ExprKind::Binary {
            op,
            left,
            right,
            point: None,
        } = &value.kind
        else {
            return Err(invalid());
        };
        let normal = [left.ty != hir::Type::Never, right.ty != hir::Type::Never];
        let ready = normal.iter().all(|value| *value);
        let arithmetic = matches!(op.as_str(), "+" | "-" | "*" | "/" | "%");
        let shift = Self::is_shift(op);
        let checked = ready && matches!(left.ty, hir::Type::Int { .. }) && (arithmetic || shift);
        let plain = matches!(
            op.as_str(),
            "&" | "|" | "^" | "==" | "!=" | "<" | "<=" | ">" | ">="
        );
        if !(arithmetic || shift || plain)
            || shift && ready && (right.ty != Self::SHIFT_COUNT || left.ty != value.ty || !checked)
            || plan.normal != normal
            || plan.checked != checked
            || plan.equality != (ready && matches!(op.as_str(), "==" | "!="))
            || ready != (value.ty != hir::Type::Never)
        {
            return Err(invalid());
        }
        let types = types::Types {
            inputs: [types::Class::of(&left.ty), types::Class::of(&right.ty)],
            result: types::Class::of(&value.ty),
        };
        let mut fields = [None; 2];
        for (step, (primary, value)) in plan.primary.iter().zip([left, right]).enumerate() {
            if !primary {
                continue;
            }
            let hir::ExprKind::Primary(input) = &value.kind else {
                return Err(invalid());
            };
            let hir::Type::Record {
                primary,
                fields: slots,
            } = &input.ty
            else {
                return Err(invalid());
            };
            if let types::Class::SharedScalar(kind) = types.inputs[step] {
                if types::Class::of(primary) != types::Class::SharedScalar(kind) {
                    return Err(invalid());
                }
                fields[step] = Some(slots.len());
            }
        }
        if !Binary::valid_fields(types, plan.primary, fields) {
            return Err(invalid());
        }
        let key = SequenceSource::Expr(id);
        let mut sequence = self.prepare_sequence(key, inputs.map(Some).to_vec(), span)?;
        sequence.edges.clear();
        let mut edges = vec![Edge::new(
            Port::Entry(id),
            Port::Entry(inputs[0]),
            Route::Next,
        )];
        let mut from = Port::Normal(inputs[0]);
        if plan.primary[0] {
            let stage = Port::Projection { point: id, step: 0 };
            edges.push(Edge::new(from, stage, Route::Next));
            from = stage;
        }
        if normal[0] {
            sequence
                .edges
                .push(Edge::new(from, Port::Entry(inputs[1]), Route::Next));
            let mut from = Port::Normal(inputs[1]);
            if plan.primary[1] {
                let stage = Port::Projection { point: id, step: 1 };
                edges.push(Edge::new(from, stage, Route::Next));
                from = stage;
            }
            if normal[1] {
                edges.push(Edge::new(from, Port::Operation(id), Route::Next));
                let route = if checked { Route::Checked } else { Route::Next };
                edges.push(Edge::new(Port::Operation(id), Port::Normal(id), route));
            }
        }
        let binary = Binary {
            owner: self.owner,
            inputs,
            op: op.clone(),
            plan,
            types,
            fields,
            control: self.control,
            span,
            edges,
        };
        match (self.binaries.get(&id), self.sequences.get(&key)) {
            (Some(prior), Some(seq)) if *prior == binary && *seq == sequence => return Ok(()),
            (None, None) => (),
            _ => return Err(invalid()),
        }
        if !self.edge_room(binary.edges.len() + sequence.edges.len()) {
            return Err(budget());
        }
        self.binary_edges += binary.edges.len();
        self.sequence_edges += sequence.edges.len();
        self.binaries.insert(id, binary);
        self.sequences.insert(key, sequence);
        Ok(())
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod records;

pub(super) mod types;
