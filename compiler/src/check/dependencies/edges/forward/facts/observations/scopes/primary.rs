use super::*;
use crate::check::dependencies::{
    ScalarKind,
    bodies::{Layout, completion::Shape},
};

impl Checker {
    pub(in crate::check::dependencies::edges::forward) fn scalar_scope_type(
        &mut self,
        block: hir::BlockId,
        span: Span,
    ) -> Result<Option<Scalar>> {
        let body = self.bodies.get(&block).ok_or_else(|| invalid(span))?;
        if let Some(scalar) = body.scalar {
            return Ok(Some(scalar));
        }
        if !matches!(body.completion.result, Shape::Record { .. }) {
            return Ok(None);
        }
        self.validate_result_layout(block, span)?;
        let Layout::Slots(slots) = &self.bodies[&block].layout else {
            return Err(invalid(span));
        };
        if !self.flow.spend(slots.len() + 1) {
            return Err(budget(span));
        }
        for slot in slots {
            let Shape::Scalar(kind) = slot.shape else {
                return Ok(None);
            };
            if slot.mutable
                || (Scalar {
                    kind,
                    nullable: false,
                })
                .shape()
                .is_none()
            {
                return Ok(None);
            }
        }
        let Shape::Scalar(kind) = slots[0].shape else {
            return Err(invalid(span));
        };
        Ok(Some(Scalar {
            kind,
            nullable: false,
        }))
    }

    pub(in super::super::super) fn scalar_record_slot(
        &mut self,
        reports: &Reports,
        input: PointId,
        owner: usize,
        kind: Option<ScalarKind>,
        span: Span,
    ) -> Result<Option<consumers::Slot>> {
        if let Some(slot) = self.primary_slot(reports, input, owner, span)? {
            return Ok(Some(slot));
        }
        let Some(kind) = kind else { return Ok(None) };
        if self.dispatch_ops.is_empty() {
            return Ok(None);
        }
        if let Some(slot) = self.dispatch_primary_slot(reports, input, owner, kind, span)? {
            let point = self.bodies[&slot.block]
                .parent
                .ok_or_else(|| invalid(span))?;
            return Ok(self
                .scalar_dispatch_receiver(reports, point, slot.block, owner, span)?
                .is_some()
                .then_some(slot));
        }
        if reports.record_receivers.is_empty() {
            return Ok(None);
        }
        self.receiver_primary_slot(reports, input, owner, kind, span)
    }

    pub(in super::super::super) fn scalar_dispatch_receiver<'a>(
        &mut self,
        reports: &'a Reports,
        point: PointId,
        block: hir::BlockId,
        owner: usize,
        span: Span,
    ) -> Result<Option<Receiver<'a>>> {
        if !self.flow.spend(
            reports.receivers.len().checked_ilog2().unwrap_or(0) as usize
                + reports.effects.len().checked_ilog2().unwrap_or(0) as usize
                + 6,
        ) {
            return Err(budget(span));
        }
        let Some((reported, Effect::Dispatch(op))) = reports.effects.get(&point) else {
            return Err(invalid(span));
        };
        if *reported != owner || op.block != block {
            return Err(invalid(span));
        }
        if !op.initialized {
            return Ok(None);
        }
        let receiver = match op.receiver {
            Shape::Record { .. } => {
                if !self.flow.spend(
                    reports.record_receivers.len().checked_ilog2().unwrap_or(0) as usize
                        + self.bodies.len().checked_ilog2().unwrap_or(0) as usize
                        + 2,
                ) {
                    return Err(budget(span));
                }
                let Some(record) = reports.record_receivers.get(&point) else {
                    return Ok(None);
                };
                if (record.owner, record.local, record.input) != (owner, op.local, op.input)
                    || self.record_input_block(reports, op.input, owner, record.kind, span)?
                        != Some(record.block)
                    || self.bodies.get(&record.block).is_none_or(|body| {
                        body.owner != owner || body.completion.result != op.receiver
                    })
                    || self.scalar_scope_type(record.block, span)?
                        != Some(Scalar {
                            kind: record.kind,
                            nullable: false,
                        })
                {
                    return Err(invalid(span));
                }
                Receiver::Record(record)
            }
            Shape::Scalar(_) => {
                let Some(scalar) = op.scalar else {
                    return Ok(None);
                };
                if scalar.shape() != Some(op.receiver) {
                    return Err(invalid(span));
                }
                Receiver::Scalar(scalar)
            }
            _ => return Ok(None),
        };
        let Some(registered) = reports.receivers.get(&op.local) else {
            return Ok(None);
        };
        if *registered != (owner, point, None) {
            return Err(invalid(span));
        }
        Ok(Some(receiver))
    }
}

#[cfg(test)]
mod tests;
