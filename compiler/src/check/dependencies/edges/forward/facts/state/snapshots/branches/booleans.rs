use super::*;
use domain::Values;

impl Snapshots {
    pub(super) fn refine(
        &mut self,
        input: PointId,
        integer: Option<guards::Constraint>,
        id: usize,
        value: bool,
        flow: &mut Flow,
        span: Span,
    ) -> Result<Value> {
        match self.refine_state(input, integer, id, value, flow, span)? {
            Some(after) => self.keep(after, span),
            None => Ok(Value::Known(id)),
        }
    }

    pub(super) fn refine_state(
        &self,
        input: PointId,
        integer: Option<guards::Constraint>,
        id: usize,
        value: bool,
        flow: &mut Flow,
        span: Span,
    ) -> Result<Option<State>> {
        if !flow.spend(6) {
            return Err(budget(span));
        }
        let before = Value::Known(id);
        let state = self.states.get(id).ok_or_else(|| invalid(span))?;
        let row = self
            .rows
            .get(&Port::Normal(input))
            .ok_or_else(|| invalid(span))?;
        let fact = self.expressions.get(&input).ok_or_else(|| invalid(span))?;
        let scalar = fact.value.as_ref().ok_or_else(|| invalid(span))?;
        let full = Domain {
            values: Some(Values::Bool(3)),
            null: false,
        };
        if row.owner != state.owner()
            || fact.owner != state.owner()
            || row.before != before
            || row.after != before
            || scalar.control
            || scalar.domain != full
        {
            return Err(invalid(span));
        }
        if let Some(test) = integer {
            if scalar.local.is_some() || scalar.version.is_some() {
                return Err(invalid(span));
            }
            return self.integer_state(test, id, value, flow, span);
        }
        let Some(local) = scalar.local else {
            return Ok(None);
        };
        if !flow.spend(state.cells.depth() + 4) {
            return Err(budget(span));
        }
        let cell = state.get(local).ok_or_else(|| invalid(span))?;
        let Data::Initialized {
            version: current,
            domain: Some(domain),
            origin,
        } = &cell.data
        else {
            return Err(invalid(span));
        };
        if scalar
            .version
            .is_some_and(|version| version.owner != state.owner() || version.local != local)
            || scalar.version != *current
            || *domain != full
            || *origin != scalar.origin
            || cell.control
        {
            return Err(invalid(span));
        }
        let cell = Cell {
            data: Data::Initialized {
                version: *current,
                domain: Some(Domain::boolean(value)),
                origin: *origin,
            },
            control: false,
        };
        let mut after = state.snapshot(flow, span, self.room())?;
        after.put(local, &cell, flow, span, self.room())?;
        Ok(Some(after))
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod places;

#[cfg(test)]
mod logical;
