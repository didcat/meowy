use super::*;
use domain::Values;

impl Snapshots {
    pub(super) fn integer(
        &mut self,
        test: guards::Constraint,
        id: usize,
        taken: bool,
        flow: &mut Flow,
        span: Span,
    ) -> Result<Value> {
        match self.integer_state(test, id, taken, flow, span)? {
            Some(after) => self.keep(after, span),
            None => Ok(Value::Known(id)),
        }
    }

    pub(super) fn integer_state(
        &self,
        test: guards::Constraint,
        id: usize,
        taken: bool,
        flow: &mut Flow,
        span: Span,
    ) -> Result<Option<State>> {
        if !flow.spend(8) {
            return Err(budget(span));
        }
        let state = self.states.get(id).ok_or_else(|| invalid(span))?;
        let read = self
            .comparison_operand(state.owner(), test.read, span)?
            .ok_or_else(|| invalid(span))?;
        let local = read.local.ok_or_else(|| invalid(span))?;
        let Value::Known(saved) = self.rows[&Port::Normal(test.read)].after else {
            return Err(invalid(span));
        };
        let prior = &self.states[saved];
        if !flow.spend(prior.cells.depth() + state.cells.depth() + read.domain.weight() + 3) {
            return Err(budget(span));
        }
        let old = prior.get(local).ok_or_else(|| invalid(span))?;
        let Data::Initialized {
            version,
            domain: Some(domain),
            origin,
        } = &old.data
        else {
            return Err(invalid(span));
        };
        if read.control
            || old.control
            || read.version != *version
            || read.origin != *origin
            || read.domain != *domain
            || domain.null
            || !matches!(domain.values, Some(Values::Int(_)))
            || version.is_some_and(|v| v.owner != state.owner() || v.local != local)
        {
            return Err(invalid(span));
        }

        let Some(cell) = state.get(local) else {
            return Ok(None);
        };
        let Data::Initialized {
            version,
            domain: Some(domain),
            origin,
        } = &cell.data
        else {
            return Ok(None);
        };
        if cell.control || read.version != *version || (version.is_none() && saved != id) {
            return Ok(None);
        }
        let Some(Values::Int(values)) = &domain.values else {
            return Err(invalid(span));
        };
        if domain.null || read.origin != *origin {
            return Err(invalid(span));
        }
        let narrowed =
            values.constrain(test.value, test.order, taken != test.negate, flow, span)?;
        if narrowed.as_ref() == Some(values) {
            return Ok(None);
        }
        let cell = Cell {
            data: Data::Initialized {
                version: *version,
                domain: Some(Domain {
                    values: narrowed.map(Values::Int),
                    null: false,
                }),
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
mod histories;

#[cfg(test)]
mod compound;

#[cfg(test)]
mod alternatives;
