use super::*;
use crate::check::dependencies::edges::forward::results::Sources;

impl Observations<'_, '_> {
    pub(in super::super::super) fn literal_operand(
        &self,
        owner: usize,
        mut point: PointId,
        literal: PointId,
        flow: &mut crate::flow::Flow,
        span: Span,
    ) -> Result<bool> {
        let Some(reports) = self.reports else {
            return Ok(false);
        };
        for _ in 0..=self.forwarded.len() + self.sources.len() {
            if point == literal {
                return Ok(true);
            }
            if !flow.spend(5) {
                return Err(budget(span));
            }
            let port = Port::Normal(point);
            if let Some(forward) = self.forwarded.get(&port) {
                if forward.owner != owner || forward.control {
                    return Err(invalid(span));
                }
                match forward.input {
                    Port::Normal(input) => point = input,
                    Port::BlockResult(block) => {
                        let Some(input) =
                            self.constant_emission(reports, owner, block, flow, span)?
                        else {
                            return Ok(false);
                        };
                        point = input;
                    }
                    _ => return Ok(false),
                }
                continue;
            }
            let Some((
                reported,
                Effect::Read {
                    local,
                    storage,
                    normal,
                    control,
                },
            )) = self.sources.get(&port).copied()
            else {
                return Ok(false);
            };
            if *reported != owner || local != storage || !normal || *control {
                return Err(invalid(span));
            }
            if !flow.spend(reports.initializers.len().checked_ilog2().unwrap_or(0) as usize + 2) {
                return Err(budget(span));
            }
            let Some(init) = reports.initializers.get(local) else {
                return Ok(false);
            };
            if init.owner != owner {
                return Err(invalid(span));
            }
            let Some(input) = init.input else {
                return Ok(false);
            };
            point = input;
        }
        Err(invalid(span))
    }

    pub(self) fn constant_emission(
        &self,
        reports: &Reports,
        owner: usize,
        block: hir::BlockId,
        flow: &mut crate::flow::Flow,
        span: Span,
    ) -> Result<Option<PointId>> {
        if !flow.spend(reports.results.len().checked_ilog2().unwrap_or(0) as usize + 5) {
            return Err(budget(span));
        }
        let Some((reported, result)) = reports.results.get(&block) else {
            return Ok(None);
        };
        let Some(Sources::Candidates(sources)) =
            result.slots.as_ref().and_then(|slots| slots.first())
        else {
            return Ok(None);
        };
        let [source] = sources.as_slice() else {
            return Ok(None);
        };
        let Some(emission) = self.emissions.get(&source.emission) else {
            return Ok(None);
        };
        if *reported != owner
            || source.target != 0
            || emission.owner != owner
            || emission.target != block
            || emission.statement != source.statement
        {
            return Err(invalid(span));
        }
        Ok(
            (emission.reached && emission.normal && emission.control == Some(false))
                .then_some(emission.input),
        )
    }
}
