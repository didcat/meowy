use super::*;
use expressions::Scalar;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(in super::super) struct Selected {
    pub(in super::super) state: Option<usize>,
    pub(in super::super) integer: Option<Constraint>,
    pub(in super::super) bypasses: Vec<usize>,
}

impl Selected {
    pub(super) fn weight(&self) -> usize {
        1 + usize::from(self.integer.is_some()) + self.bypasses.len()
    }
}

impl Snapshots {
    pub(super) fn logical_guard<'a>(
        &'a self,
        input: &Input,
        (mut state, mut value): (usize, &'a Scalar),
        taken: bool,
        observations: &observations::Observations<'_, '_>,
        flow: &mut Flow,
        span: Span,
    ) -> Result<Option<Selected>> {
        if observations.logical.is_empty() {
            return Ok(None);
        }

        let owner = input.source.owner;
        let mut source = input.source.input;
        let mut selected = false;
        let mut bypasses = Vec::new();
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
            if !Self::guard_source(source, point, owner, observations, flow, span)? {
                break;
            }
            let Some(paths) = self.logical_paths(point, logical, state, taken, flow, span)? else {
                break;
            };
            selected = true;
            if let Some(bypass) = paths.bypass {
                if bypasses.len() >= self.room() || !flow.spend(1) {
                    return Err(budget(span));
                }
                bypasses.push(bypass);
            }
            let Some((next, right)) = paths.right else {
                return Ok(Some(Selected {
                    state: bypasses.pop(),
                    integer: None,
                    bypasses,
                }));
            };
            source = logical.right;
            state = next;
            value = right;
        }

        if !selected {
            return Ok(None);
        }
        let integer = if value.domain.values == Some(Values::Bool(3)) {
            self.integer_constraint(owner, source, value, observations, flow, span)?
        } else {
            None
        };
        Ok(Some(Selected {
            state: Some(state),
            integer,
            bypasses,
        }))
    }
}

#[cfg(test)]
mod tests;
