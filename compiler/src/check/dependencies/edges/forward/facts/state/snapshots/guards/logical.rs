use super::*;
use expressions::Scalar;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) struct Selected {
    pub(in super::super) state: usize,
    pub(in super::super) taken: bool,
    pub(in super::super) integer: Option<Constraint>,
}

impl Selected {
    pub(super) fn weight(self) -> usize {
        1 + usize::from(self.integer.is_some())
    }
}

impl Snapshots {
    pub(super) fn logical_guard<'a>(
        &'a self,
        input: &Input,
        mut value: &'a Scalar,
        mut state: usize,
        observations: &observations::Observations<'_, '_>,
        flow: &mut Flow,
        span: Span,
    ) -> Result<Option<Selected>> {
        if observations.logical.is_empty() {
            return Ok(None);
        }

        let owner = input.source.owner;
        let mut source = input.source.input;
        let mut taken = None;
        while let Some(Origin::Expression(origin, point)) = value.origin {
            if value.local.is_some()
                || value.version.is_some()
                || value.control
                || value.domain.values != Some(Values::Bool(3))
            {
                break;
            }
            if !flow.spend(2) {
                return Err(budget(span));
            }
            let Some(logical) = observations.logical.get(&Port::Normal(point)) else {
                break;
            };
            if origin != owner {
                return Err(invalid(span));
            }
            if taken == Some(logical.or)
                || !Self::guard_source(source, point, owner, observations, flow, span)?
            {
                break;
            }
            let Some((next, right)) = self.logical_selected(point, logical, state, flow, span)?
            else {
                break;
            };
            taken = Some(!logical.or);
            source = logical.right;
            state = next;
            value = right;
        }

        let Some(taken) = taken else {
            return Ok(None);
        };
        let integer = if value.domain.values == Some(Values::Bool(3)) {
            self.integer_constraint(owner, source, value, observations, flow, span)?
        } else {
            None
        };
        Ok(Some(Selected {
            state,
            taken,
            integer,
        }))
    }
}

#[cfg(test)]
mod tests;
