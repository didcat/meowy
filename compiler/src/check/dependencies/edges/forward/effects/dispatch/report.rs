use super::*;
use crate::check::dependencies::bodies::{Scalar, completion::Shape};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Observed {
    pub(crate) input: PointId,
    pub(crate) local: crate::hir::LocalId,
    pub(crate) block: crate::hir::BlockId,
    pub(crate) receiver: Shape,
    pub(crate) scalar: Option<Scalar>,
    pub(crate) normal: bool,
    pub(crate) control: bool,
    pub(crate) initialized: bool,
    pub(crate) result: bool,
}

impl Observed {
    pub(in super::super::super) fn matches(
        &self,
        op: &crate::check::dependencies::Dispatch,
    ) -> bool {
        self.input == op.input
            && self.local == op.local
            && self.block == op.block
            && self.receiver == op.receiver
            && self.scalar == op.scalar
            && self.normal == op.normal
            && self.control == op.control
    }
}

impl Checker {
    pub(in super::super) fn record_dispatch_effect(
        &mut self,
        owner: usize,
        port: Port,
        effects: &mut Effects,
        limit: usize,
        span: Span,
    ) -> Result<()> {
        let budget = || Diagnostic::unsupported("proof dispatch-effect budget exhausted", span);
        let invalid = || Diagnostic::unsupported("proof dispatch-effect identity mismatch", span);
        let id = match port {
            Port::Operation(id) | Port::Normal(id) => id,
            _ => return Err(invalid()),
        };
        if !self.flow.spend(
            self.dispatch_ops.len().checked_ilog2().unwrap_or(0) as usize
                + effects.len().checked_ilog2().unwrap_or(0) as usize * 2
                + 11,
        ) {
            return Err(budget());
        }
        let op = self.dispatch_ops.get(&id).ok_or_else(invalid)?;
        if op.owner != owner || !op.input_normal || (!op.normal && port == Port::Normal(id)) {
            return Err(invalid());
        }
        if let Some((prior_owner, effect)) = effects.get(&id) {
            let Effect::Dispatch(prior) = effect else {
                return Err(invalid());
            };
            if *prior_owner != owner || !prior.matches(op) {
                return Err(invalid());
            }
        } else if effects.len() >= limit {
            return Err(budget());
        }
        let (_, Effect::Dispatch(observed)) = effects.entry(id).or_insert_with(|| {
            (
                owner,
                Effect::Dispatch(Observed {
                    input: op.input,
                    local: op.local,
                    block: op.block,
                    receiver: op.receiver,
                    scalar: op.scalar,
                    normal: op.normal,
                    control: op.control,
                    initialized: false,
                    result: false,
                }),
            )
        }) else {
            unreachable!()
        };
        match port {
            Port::Operation(_) => observed.initialized = true,
            Port::Normal(_) => observed.result = true,
            _ => unreachable!(),
        }
        Ok(())
    }
}
