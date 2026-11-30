use super::*;
use crate::check::dependencies::{ScalarKind, bodies::completion::Shape};

impl Snapshots {
    pub(super) fn receiver_expression(
        &mut self,
        point: PointId,
        forward: &observations::Forward,
        observations: &observations::Observations<'_, '_>,
        flow: &mut Flow,
        span: Span,
    ) -> Result<()> {
        if !flow.spend(24) {
            return Err(budget(span));
        }
        let owner = forward.owner;
        let Port::Operation(dispatch) = forward.input else {
            return Err(invalid(span));
        };
        let Some((init_owner, Effect::Dispatch(op))) =
            observations.sources.get(&forward.input).copied()
        else {
            return Err(invalid(span));
        };
        let read = Port::Operation(point);
        let Some((
            read_owner,
            Effect::Read {
                local,
                storage,
                normal: true,
                control,
            },
        )) = observations.sources.get(&read).copied()
        else {
            return Err(invalid(span));
        };
        if *init_owner != owner
            || *read_owner != owner
            || !op.initialized
            || op.local != *local
            || local != storage
            || *control != forward.control
            || point == dispatch
            || point == op.input
        {
            return Err(invalid(span));
        }
        let (block, kind, fact) = match op.receiver {
            Shape::Scalar(kind)
                if op.result && observations.records.get(&dispatch) == Some(&op.block) =>
            {
                (None, kind, self.expressions.get(&op.input))
            }
            Shape::Record { .. } => {
                if !flow.spend(9) {
                    return Err(budget(span));
                }
                let entry = observations
                    .record_inputs
                    .get(&op.block)
                    .ok_or_else(|| invalid(span))?;
                let input = entry.record;
                let source = self.records.get(&op.input);
                if entry.point != dispatch
                    || input.owner != owner
                    || input.local != *local
                    || input.input != op.input
                    || source
                        .is_some_and(|(block, fact)| *block != input.block || fact.owner != owner)
                {
                    return Err(invalid(span));
                }
                (Some(input.block), input.kind, source.map(|(_, fact)| fact))
            }
            _ => return Err(invalid(span)),
        };
        let init = self.receiver_history(owner, Port::Normal(op.input), forward.input, span)?;
        let result = self.receiver_history(owner, read, Port::Normal(point), span)?;
        let value = self.saved_receiver_value(
            owner,
            (kind, fact),
            (init, result),
            op.control || forward.control,
            flow,
            span,
        )?;
        let fact = Fact { owner, value };
        match block {
            Some(block) => self.record_primary(point, block, fact, flow, span),
            None => self.record_expression(point, fact, flow, span),
        }
    }

    pub(self) fn saved_receiver_value(
        &self,
        owner: usize,
        source: (ScalarKind, Option<&Fact>),
        history: (&Row, &Row),
        control: bool,
        flow: &mut Flow,
        span: Span,
    ) -> Result<Option<Scalar>> {
        let (kind, fact) = source;
        let (init, result) = history;
        if fact.is_some_and(|fact| fact.owner != owner) {
            return Err(invalid(span));
        }
        let Value::Known(id) = result.after else {
            return Ok(None);
        };
        let state = self.states.get(id).ok_or_else(|| invalid(span))?;
        if state.owner() != owner {
            return Err(invalid(span));
        }
        if state.reach == FALSE {
            return Ok(Some(Scalar {
                domain: Domain::BOTTOM,
                origin: None,
                local: None,
                version: None,
                control: control || result.control.unwrap_or(true),
            }));
        }
        let (Value::Known(id), Some(entry), Some(current), Some(value)) = (
            init.after,
            init.control,
            result.control,
            fact.and_then(|fact| fact.value.as_ref()),
        ) else {
            return Ok(None);
        };
        let state = self.states.get(id).ok_or_else(|| invalid(span))?;
        if state.owner() != owner {
            return Err(invalid(span));
        }
        let declared = Domain::scalar(kind, flow, span)?.ok_or_else(|| invalid(span))?;
        if state.reach == FALSE || !value.domain.fits(&declared, flow, span)? {
            return Ok(None);
        }
        let weight = 1 + value.domain.weight() + usize::from(value.origin.is_some());
        if weight > self.parts || !flow.spend(weight) {
            return Err(budget(span));
        }
        Ok(Some(Scalar {
            domain: value.domain.clone(),
            origin: value.origin,
            local: None,
            version: None,
            control: value.control || control || entry || current,
        }))
    }

    pub(self) fn receiver_history(
        &self,
        owner: usize,
        from: Port,
        to: Port,
        span: Span,
    ) -> Result<&Row> {
        let row = self.rows.get(&to).ok_or_else(|| invalid(span))?;
        let input = self.rows.get(&from);
        if row.owner != owner
            || row.before != row.after
            || input.is_some_and(|input| input.owner != owner || input.before != input.after)
            || row.before != input.map_or(Value::Missing, |input| input.after)
            || row.control != input.and_then(|input| input.control)
        {
            return Err(invalid(span));
        }
        Ok(row)
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod boundaries;

#[cfg(test)]
mod records;
