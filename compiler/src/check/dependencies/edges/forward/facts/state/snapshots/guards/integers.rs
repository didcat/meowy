use super::*;
use crate::check::dependencies::{BinaryClass, ScalarKind, ScalarLiteral};
use expressions::{Scalar, comparisons::predicate};
use std::cmp::Ordering;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) struct Constraint {
    pub(in super::super) read: PointId,
    pub(in super::super) value: i128,
    pub(in super::super) order: Ordering,
    pub(in super::super) negate: bool,
}

impl Snapshots {
    pub(super) fn integer_constraint(
        &self,
        owner: usize,
        source: PointId,
        guard: &Scalar,
        observations: &observations::Observations<'_, '_>,
        flow: &mut Flow,
        span: Span,
    ) -> Result<Option<Constraint>> {
        let Some(Origin::Expression(origin, point)) = guard.origin else {
            return Ok(None);
        };
        if guard.local.is_some() || observations.binary_results.is_empty() {
            return Ok(None);
        }
        if !flow.spend(5) {
            return Err(budget(span));
        }
        let Some(comparison) = observations.binary_results.get(&point) else {
            return Ok(None);
        };
        let (reported, Effect::Binary(op)) = comparison.source else {
            return Err(invalid(span));
        };
        if origin != owner || *reported != owner || comparison.point != point {
            return Err(invalid(span));
        }
        let BinaryClass::Scalar(kind @ ScalarKind::Int { .. }) = op.types.inputs[0] else {
            return Ok(None);
        };
        if !op.direct_scalar_comparison() || !op.result || comparison.control != Some(false) {
            return Err(invalid(span));
        }

        if !Self::guard_source(source, point, owner, observations, flow, span)? {
            return Ok(None);
        }

        let [left, right] = op.inputs;
        let (order, negate) = predicate(op.op, span)?;
        for (read, other, order) in [(left, right, order), (right, left, order.reverse())] {
            if !flow.spend(12) {
                return Err(budget(span));
            }
            let place = self
                .scalar_operand(owner, Port::Normal(read), span)?
                .ok_or_else(|| invalid(span))?;
            if place.local.is_none() {
                continue;
            }
            let bound = self
                .scalar_operand(owner, Port::Normal(other), span)?
                .ok_or_else(|| invalid(span))?;
            let Some(Origin::Expression(source, literal)) = bound.origin else {
                continue;
            };
            let Some((reported, Effect::Scalar(leaf))) =
                observations.sources.get(&Port::Normal(literal)).copied()
            else {
                continue;
            };
            let Some(ScalarLiteral::Int(value)) = leaf.value else {
                return Err(invalid(span));
            };
            if source != owner
                || *reported != owner
                || leaf.ty != kind
                || !leaf.result
                || leaf.control
                || place.control
                || bound.control
                || bound.domain != Domain::integer(value, flow, span)?
            {
                return Err(invalid(span));
            }
            if !observations.literal_operand(owner, other, literal, flow, span)? {
                continue;
            }

            return Ok(Some(Constraint {
                read,
                value,
                order,
                negate,
            }));
        }
        Ok(None)
    }
}
