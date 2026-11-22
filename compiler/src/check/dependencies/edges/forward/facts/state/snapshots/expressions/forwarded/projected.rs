use super::*;

impl Snapshots {
    pub(in super::super) fn projected_expression(
        &mut self,
        point: PointId,
        forward: &Forward,
        observations: &observations::Observations<'_, '_>,
        flow: &mut Flow,
        span: Span,
    ) -> Result<()> {
        let value = self.projected_value(point, forward, observations, flow, span)?;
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

    pub(self) fn projected_value(
        &self,
        point: PointId,
        forward: &Forward,
        observations: &observations::Observations<'_, '_>,
        flow: &mut Flow,
        span: Span,
    ) -> Result<Option<Scalar>> {
        if !flow.spend(12) {
            return Err(budget(span));
        }
        let port = Port::Projection { point, step: 0 };
        let primary = observations
            .primaries
            .get(&port)
            .ok_or_else(|| invalid(span))?;
        let row = self
            .rows
            .get(&Port::Normal(point))
            .ok_or_else(|| invalid(span))?;
        let input = self.rows.get(&port);
        let fact = self.projections.get(&port);
        if forward.input != port
            || primary.owner != forward.owner
            || row.owner != forward.owner
            || row.before != row.after
            || row.before != input.map_or(Value::Missing, |input| input.after)
            || row.control != input.and_then(|input| input.control)
            || input
                .is_some_and(|input| input.owner != forward.owner || input.before != input.after)
            || fact.is_some_and(|fact| fact.owner != forward.owner || input.is_none())
        {
            return Err(invalid(span));
        }
        let Some(scope) = observations.scopes.get(&primary.block) else {
            return Ok(None);
        };
        if scope.owner != forward.owner {
            return Err(invalid(span));
        }
        let Value::Known(id) = row.after else {
            return Ok(None);
        };
        let state = self.states.get(id).ok_or_else(|| invalid(span))?;
        if state.owner() != forward.owner {
            return Err(invalid(span));
        }
        if state.reach == FALSE {
            return Ok(Some(Scalar {
                domain: Domain::BOTTOM,
                local: None,
                version: None,
                origin: None,
                control: forward.control || row.control.unwrap_or(true),
            }));
        }
        let (Some(control), Some(value)) = (row.control, fact.and_then(|fact| fact.value.as_ref()))
        else {
            return Ok(None);
        };
        if value.local.is_some() || value.version.is_some() {
            return Err(invalid(span));
        }
        if !value
            .domain
            .fits(&scope.declared(flow, span)?, flow, span)?
        {
            return Ok(None);
        }
        let weight = fact.unwrap().weight();
        if weight > self.parts || !flow.spend(weight) {
            return Err(budget(span));
        }
        let mut value = value.clone();
        value.control |= forward.control || control;
        Ok(Some(value))
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod boundaries;
