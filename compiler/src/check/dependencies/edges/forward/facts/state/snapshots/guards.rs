use super::super::super::guards::Input;
use super::*;
use domain::Values;

mod integers;
mod logical;
pub(super) use integers::Constraint;
pub(super) use logical::{Refinement, Selected};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Authority {
    Unknown,
    Dependent,
    Bottom,
    Boolean(u8),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Fact {
    pub(super) input: Input,
    pub(super) authority: Authority,
    pub(super) integer: Option<Constraint>,
    pub(super) selected: [Option<Selected>; 2],
}

impl Snapshots {
    pub(super) fn observe_guard(
        &mut self,
        port: Port,
        input: &Input,
        observations: &observations::Observations<'_, '_>,
        flow: &mut Flow,
        span: Span,
    ) -> Result<()> {
        if self.guards.len() >= MAX_EDGES || !flow.spend(9) {
            return Err(budget(span));
        }
        let Port::Normal(point) = port else {
            return Err(invalid(span));
        };
        let row = self.rows.get(&port).ok_or_else(|| invalid(span))?;
        let source = self.rows.get(&Port::Normal(input.source.input));
        let fact = self.expressions.get(&input.source.input);
        if point == input.point
            || point == input.source.input
            || !input.source.normal
            || input.source.control && input.control != Some(true)
            || row.owner != input.source.owner
            || row.before != row.after
            || source.is_some_and(|source| {
                source.owner != row.owner
                    || matches!(row.before, Value::Known(_)) && source.after != row.before
            })
            || fact.is_some_and(|fact| fact.owner != row.owner || source.is_none())
        {
            return Err(invalid(span));
        }
        let state = match row.before {
            Value::Missing => None,
            Value::Known(id) => {
                let state = self.states.get(id).ok_or_else(|| invalid(span))?;
                if state.owner() != row.owner {
                    return Err(invalid(span));
                }
                Some(state)
            }
        };
        let value = fact.and_then(|fact| fact.value.as_ref());
        let values = match value.map(|value| &value.domain) {
            Some(domain) if *domain == Domain::BOTTOM => Some(0),
            Some(Domain {
                values: Some(Values::Bool(values)),
                null: false,
            }) if (1..=3).contains(values) => Some(*values),
            None => None,
            _ => return Err(invalid(span)),
        };
        let authority = if input.control == Some(true) || value.is_some_and(|value| value.control) {
            Authority::Dependent
        } else if input.control.is_none() || state.is_none() {
            Authority::Unknown
        } else if state.is_some_and(|state| state.reach == FALSE) || values == Some(0) {
            Authority::Bottom
        } else {
            values.map_or(Authority::Unknown, Authority::Boolean)
        };
        let (integer, selected) = match (authority, value, row.after) {
            (Authority::Boolean(3), Some(value), Value::Known(id)) => {
                let selected = [
                    self.logical_guard(input, (id, value), true, observations, flow, span)?,
                    self.logical_guard(input, (id, value), false, observations, flow, span)?,
                ];
                let integer = if selected.iter().all(Option::is_none) {
                    self.integer_constraint(
                        row.owner,
                        input.source.input,
                        value,
                        observations,
                        flow,
                        span,
                    )?
                } else {
                    None
                };
                (integer, selected)
            }
            _ => (None, [None, None]),
        };
        let std::collections::hash_map::Entry::Vacant(entry) = self.guards.entry(point) else {
            return Err(invalid(span));
        };
        let selected_parts = selected
            .iter()
            .flatten()
            .map(Selected::weight)
            .sum::<usize>();
        let parts = self
            .parts
            .checked_sub(1 + usize::from(integer.is_some()) + selected_parts)
            .ok_or_else(|| budget(span))?;
        let row = self.rows.get_mut(&port).ok_or_else(|| invalid(span))?;
        let control = match authority {
            Authority::Dependent => Some(true),
            Authority::Boolean(_) => Some(false),
            Authority::Unknown | Authority::Bottom => None,
        };
        entry.insert(Fact {
            input: *input,
            authority,
            integer,
            selected,
        });
        row.control = history::combine(row.control, control);
        self.parts = parts;
        Ok(())
    }

    pub(self) fn guard_source(
        mut from: PointId,
        point: PointId,
        owner: usize,
        observations: &observations::Observations<'_, '_>,
        flow: &mut Flow,
        span: Span,
    ) -> Result<bool> {
        while from != point {
            if !flow.spend(3) {
                return Err(budget(span));
            }
            let Some(forward) = observations.forwarded.get(&Port::Normal(from)) else {
                return Ok(false);
            };
            let Port::Normal(inner) = forward.input else {
                return Ok(false);
            };
            if forward.owner != owner || forward.control || inner <= from {
                return Err(invalid(span));
            }
            from = inner;
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests;
