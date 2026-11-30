use super::*;
use crate::check::dependencies::bodies::{Scalar, completion::Shape};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Record {
    pub(crate) owner: usize,
    pub(crate) local: hir::LocalId,
    pub(crate) input: PointId,
    pub(crate) block: hir::BlockId,
    pub(crate) kind: ScalarKind,
}

impl Checker {
    pub(in super::super) fn record_receiver_index(
        &mut self,
        program: &hir::Program,
        reports: &Reports,
        span: Span,
        mut parts: usize,
    ) -> Result<(BTreeMap<PointId, Record>, usize)> {
        let budget = || Diagnostic::unsupported("proof record-receiver budget exhausted", span);
        let invalid = || Diagnostic::unsupported("proof record-receiver identity mismatch", span);
        let mut records = BTreeMap::new();
        if reports.receivers.is_empty() {
            return Ok((records, parts));
        }
        if reports.receivers.len() > MAX_EDGES || !self.flow.spend(reports.receivers.len() + 1) {
            return Err(budget());
        }
        for (&local, &(owner, point, shared)) in &reports.receivers {
            if !self
                .flow
                .spend(reports.effects.len().checked_ilog2().unwrap_or(0) as usize + 5)
            {
                return Err(budget());
            }
            let Some((reported, effect)) = reports.effects.get(&point) else {
                continue;
            };
            let effects::Effect::Dispatch(op) = effect else {
                return Err(invalid());
            };
            if *reported != owner || op.local != local {
                return Err(invalid());
            }
            let Shape::Record { fields } = op.receiver else {
                continue;
            };
            if !self.flow.spend(
                reports.eligible.len().checked_ilog2().unwrap_or(0) as usize
                    + self.proofs.mutable.len().checked_ilog2().unwrap_or(0) as usize
                    + self.proofs.fields.len().checked_ilog2().unwrap_or(0) as usize
                    + 3,
            ) {
                return Err(budget());
            }
            if shared.is_some()
                || !op.initialized
                || !reports.eligible.contains(&local)
                || self.proofs.variable(local)
            {
                continue;
            }
            let ty = program.locals.get(local).ok_or_else(invalid)?;
            let hir::Type::Record {
                primary,
                fields: declared,
            } = ty
            else {
                return Err(invalid());
            };
            if fields != declared.len() {
                return Err(invalid());
            }
            let Some(primary) = Scalar::of(primary).filter(|ty| !ty.nullable) else {
                continue;
            };
            self.dispatch_result_body(reports, point, owner, span)?;
            let Some(block) =
                self.record_input_block(reports, op.input, owner, primary.kind, span)?
            else {
                continue;
            };
            let Some(source) = self.scalar_scope_type(block, span)? else {
                continue;
            };
            let body = &self.bodies[&block];
            let (slots, names) = body.layout.counts().ok_or_else(invalid)?;
            if !self
                .flow
                .spend(slots + names + records.len().checked_ilog2().unwrap_or(0) as usize + 4)
            {
                return Err(budget());
            }
            if body.owner != owner
                || body.completion.result != op.receiver
                || source != primary
                || !body.layout.matches(ty)
            {
                return Err(invalid());
            }
            parts = parts.checked_sub(1).ok_or_else(budget)?;
            let record = Record {
                owner,
                local,
                input: op.input,
                block,
                kind: source.kind,
            };
            if records.insert(point, record).is_some() {
                return Err(invalid());
            }
        }
        Ok((records, parts))
    }

    pub(in super::super) fn record_input_block(
        &mut self,
        reports: &Reports,
        input: PointId,
        owner: usize,
        kind: ScalarKind,
        span: Span,
    ) -> Result<Option<hir::BlockId>> {
        let slot = if let Some(slot) = self.primary_slot(reports, input, owner, span)? {
            Some(slot)
        } else if let Some(slot) = self.dispatch_primary_slot(reports, input, owner, kind, span)? {
            Some(slot)
        } else {
            self.receiver_primary_slot(reports, input, owner, kind, span)?
        };
        Ok(slot.map(|slot| slot.block))
    }

    pub(in super::super) fn read_record_receiver<'a>(
        &mut self,
        reports: &'a Reports,
        read: PointId,
        local: hir::LocalId,
        owner: usize,
        span: Span,
    ) -> Result<Option<&'a Record>> {
        if reports.record_receivers.is_empty() {
            return Ok(None);
        }
        if !self.flow.spend(
            reports.receivers.len().checked_ilog2().unwrap_or(0) as usize
                + reports.record_receivers.len().checked_ilog2().unwrap_or(0) as usize
                + 4,
        ) {
            return Err(Diagnostic::unsupported(
                "proof record-receiver budget exhausted",
                span,
            ));
        }
        let Some(&(_, dispatch, _)) = reports.receivers.get(&local) else {
            return Ok(None);
        };
        let Some(record) = reports.record_receivers.get(&dispatch) else {
            return Ok(None);
        };
        let Some(source) = self.receiver_value_input(reports, read, owner, span, true)? else {
            return Ok(None);
        };
        if record.input != source || record.owner != owner || record.local != local {
            return Err(Diagnostic::unsupported(
                "proof record-receiver identity mismatch",
                span,
            ));
        }
        Ok(Some(record))
    }
}

#[cfg(test)]
mod tests;
