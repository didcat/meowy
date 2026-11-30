use super::*;
use crate::check::dependencies::bodies::completion::Shape;

impl Snapshots {
    pub(super) fn receiver_expression(
        &mut self,
        point: PointId,
        forward: &observations::Forward,
        observations: &observations::Observations<'_, '_>,
        flow: &mut Flow,
        span: Span,
    ) -> Result<()> {
        let value = self.receiver_value(point, forward, observations, flow, span)?;
        self.record_expression(
            point,
            Fact {
                owner: forward.owner,
                value,
            },
            flow,
            span,
        )
    }

    pub(self) fn receiver_value(
        &self,
        point: PointId,
        forward: &observations::Forward,
        observations: &observations::Observations<'_, '_>,
        flow: &mut Flow,
        span: Span,
    ) -> Result<Option<Scalar>> {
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
        let Shape::Scalar(kind) = op.receiver else {
            return Err(invalid(span));
        };
        if *init_owner != owner
            || *read_owner != owner
            || !op.initialized
            || !op.result
            || op.local != *local
            || local != storage
            || *control != forward.control
            || observations.records.get(&dispatch) != Some(&op.block)
            || point == dispatch
            || point == op.input
        {
            return Err(invalid(span));
        }
        let init = self.receiver_history(owner, Port::Normal(op.input), forward.input, span)?;
        let result = self.receiver_history(owner, read, Port::Normal(point), span)?;
        let fact = self.expressions.get(&op.input);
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
                control: op.control || forward.control || result.control.unwrap_or(true),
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
            control: value.control || op.control || *control || entry || current,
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
