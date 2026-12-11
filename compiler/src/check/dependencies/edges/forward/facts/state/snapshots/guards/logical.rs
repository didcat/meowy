use super::*;
use expressions::Scalar;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum Refinement {
    Boolean(PointId),
    Integer(Constraint),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(in super::super) struct Selected {
    pub(in super::super) state: Option<usize>,
    pub(in super::super) refinement: Option<Refinement>,
    pub(in super::super) bypasses: Vec<usize>,
}

impl Selected {
    pub(super) fn weight(&self) -> usize {
        1 + usize::from(self.refinement.is_some()) + self.bypasses.len()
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
                    refinement: None,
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
        let refinement = if value.domain.values != Some(Values::Bool(3)) {
            None
        } else if value.local.is_some() {
            Some(Refinement::Boolean(source))
        } else {
            self.integer_constraint(owner, source, value, observations, flow, span)?
                .map(Refinement::Integer)
        };
        Ok(Some(Selected {
            state: Some(state),
            refinement,
            bypasses,
        }))
    }
}

#[cfg(test)]
mod tests;
