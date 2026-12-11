use super::super::super::super::effects::Effect;
use super::*;

mod binaries;
mod blocks;
mod calls;
pub(super) mod comparisons;
mod conversions;
#[cfg(test)]
mod equality;
mod forwarded;
mod logical;
mod negation;
mod primaries;
mod reads;
mod receivers;
mod records;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Scalar {
    pub(super) domain: Domain,
    pub(super) local: Option<hir::LocalId>,
    pub(super) version: Option<Version>,
    pub(super) origin: Option<Origin>,
    pub(super) control: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Fact {
    pub(super) owner: usize,
    pub(super) value: Option<Scalar>,
}

impl Fact {
    pub(super) fn weight(&self) -> usize {
        1 + self.value.as_ref().map_or(0, |value| {
            value.domain.weight()
                + usize::from(value.local.is_some())
                + usize::from(value.version.is_some())
                + usize::from(value.origin.is_some())
        })
    }
}

impl Snapshots {
    pub(super) fn expression(
        &mut self,
        port: Port,
        observations: &observations::Observations<'_, '_>,
        flow: &mut Flow,
        span: Span,
    ) -> Result<Option<bool>> {
        if !flow.spend(3) {
            return Err(budget(span));
        }
        let Port::Normal(point) = port else {
            return Ok(Some(false));
        };
        if !observations.negations.is_empty() {
            if !flow.spend(1) {
                return Err(budget(span));
            }
            if let Some(input) = observations.negations.get(&point) {
                let Effect::Unary(op) = &input.source.1 else {
                    return Err(invalid(span));
                };
                let source = observations.sources.get(&Port::Operation(point));
                if source.is_some() != op.operation
                    || source.is_some_and(|source| !std::ptr::eq(*source, input.source))
                    || observations.sources.contains_key(&port)
                    || observations.forwarded.contains_key(&port)
                    || observations.logical.contains_key(&port)
                    || observations.records.contains_key(&point)
                    || observations.binary_results.contains_key(&point)
                {
                    return Err(invalid(span));
                }
                return self.negation_expression(point, input, observations, flow, span);
            }
        }
        if !observations.binary_results.is_empty() {
            if !flow.spend(1) {
                return Err(budget(span));
            }
            if let Some(input) = observations.binary_results.get(&point) {
                if observations.sources.contains_key(&port)
                    || observations.forwarded.contains_key(&port)
                    || observations.logical.contains_key(&port)
                    || observations.records.contains_key(&point)
                    || observations
                        .sources
                        .get(&Port::Operation(point))
                        .is_some_and(|source| !std::ptr::eq(*source, input.source))
                {
                    return Err(invalid(span));
                }
                return self.binary_expression(point, input, flow, span);
            }
        }
        if !observations.records.is_empty() {
            if !flow.spend(1) {
                return Err(budget(span));
            }
            if let Some(&block) = observations.records.get(&point) {
                return self
                    .record_expression_value(point, block, observations, flow, span)
                    .map(|()| Some(false));
            }
        }
        if let Some(logical) = observations.logical.get(&port) {
            if observations.forwarded.contains_key(&port)
                || observations.sources.contains_key(&port)
            {
                return Err(invalid(span));
            }
            return self
                .logical_expression(point, logical, flow, span)
                .map(|()| Some(false));
        }
        if let Some(forward) = observations.forwarded.get(&port) {
            if observations.sources.contains_key(&port) {
                return Err(invalid(span));
            }
            if matches!(forward.input, Port::BlockResult(_)) {
                return self
                    .block_expression(point, forward, observations, flow, span)
                    .map(|()| Some(false));
            }
            if matches!(forward.input, Port::Projection { .. }) {
                return self
                    .projected_expression(point, forward, observations, flow, span)
                    .map(|()| Some(false));
            }
            if matches!(forward.input, Port::Operation(_)) {
                return self
                    .receiver_expression(point, forward, observations, flow, span)
                    .map(|()| Some(false));
            }
            return self
                .forward_expression(point, forward, flow, span)
                .map(|()| Some(false));
        }
        let Some(source) = observations.sources.get(&port) else {
            return Ok(Some(false));
        };
        if !flow.spend(3) {
            return Err(budget(span));
        }
        let (owner, effect) = *source;
        if matches!(effect, Effect::Coercion(_)) {
            return self
                .converted_expression(point, source, observations, flow, span)
                .map(|()| Some(false));
        }
        if matches!(effect, Effect::Call { .. }) {
            let control = observations
                .call_controls
                .get(&port)
                .ok_or_else(|| invalid(span))?;
            return self.call_expression(point, source, *control, flow, span);
        }
        let (normal, control) = match effect {
            Effect::Borrow(_) => return Ok(Some(false)),
            Effect::Scalar(observed) => (observed.result, observed.control),
            Effect::Read {
                normal, control, ..
            } => (*normal, *control),
            _ => return Err(invalid(span)),
        };
        let row = self.rows.get(&port).ok_or_else(|| invalid(span))?;
        if row.owner != *owner || row.before != row.after || !normal {
            return Err(invalid(span));
        }
        let value = match row.before {
            Value::Missing => None,
            Value::Known(id) => {
                let state = self.states.get(id).ok_or_else(|| invalid(span))?;
                if state.owner() != *owner {
                    return Err(invalid(span));
                }
                if state.reach == FALSE {
                    Some(Scalar {
                        domain: Domain::BOTTOM,
                        local: None,
                        version: None,
                        origin: None,
                        control,
                    })
                } else {
                    match effect {
                        Effect::Scalar(observed) => observed
                            .value
                            .map(|value| {
                                Ok(Scalar {
                                    domain: Domain::literal(value, flow, span)?,
                                    local: None,
                                    version: None,
                                    origin: Some(Origin::Expression(*owner, point)),
                                    control,
                                })
                            })
                            .transpose()?,
                        Effect::Read { local, storage, .. } if local == storage => {
                            self.read(state, *local, control, observations, flow, span)?
                        }
                        _ => return Err(invalid(span)),
                    }
                }
            }
        };
        let fact = Fact {
            owner: *owner,
            value,
        };
        self.record_expression(point, fact, flow, span)
            .map(|()| Some(false))
    }

    pub(super) fn scalar_operand(
        &self,
        owner: usize,
        port: Port,
        span: Span,
    ) -> Result<Option<&Scalar>> {
        let row = self.rows.get(&port);
        let fact = match port {
            Port::Normal(point) => self.expressions.get(&point),
            Port::Projection { step: 0 | 1, .. } => self.projections.get(&port),
            _ => return Err(invalid(span)),
        };
        if row.is_some_and(|row| row.owner != owner || row.before != row.after)
            || fact.is_some_and(|fact| fact.owner != owner || row.is_none())
        {
            return Err(invalid(span));
        }
        let Some(Value::Known(id)) = row.map(|row| row.after) else {
            return Ok(None);
        };
        let state = self.states.get(id).ok_or_else(|| invalid(span))?;
        if state.owner() != owner {
            return Err(invalid(span));
        }
        Ok(fact.and_then(|fact| fact.value.as_ref()))
    }

    pub(self) fn expression_history(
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

    pub(super) fn record_expression(
        &mut self,
        point: PointId,
        fact: Fact,
        flow: &mut Flow,
        span: Span,
    ) -> Result<()> {
        self.record_expression_with_bottom(point, fact, None, flow, span)
    }

    pub(self) fn record_expression_with_bottom(
        &mut self,
        point: PointId,
        fact: Fact,
        bottom: Option<State>,
        flow: &mut Flow,
        span: Span,
    ) -> Result<()> {
        let weight = fact.weight();
        if self.expressions.len() >= MAX_EDGES || !flow.spend(weight + 2) {
            return Err(budget(span));
        }
        if self.expressions.contains_key(&point) {
            return Err(invalid(span));
        }
        let reserved = weight + bottom.as_ref().map_or(0, State::allocation);
        let parts = self
            .parts
            .checked_sub(reserved)
            .ok_or_else(|| budget(span))?;
        if let Some(state) = bottom {
            let id = self.states.len();
            if id >= MAX_EDGES {
                return Err(budget(span));
            }
            let row = self
                .rows
                .get_mut(&Port::Normal(point))
                .ok_or_else(|| invalid(span))?;
            if state.reach != FALSE
                || state.owner() != row.owner
                || fact.owner != row.owner
                || row.before != row.after
                || !matches!(row.after, Value::Known(_))
                || fact
                    .value
                    .as_ref()
                    .is_none_or(|value| value.domain != Domain::BOTTOM)
            {
                return Err(invalid(span));
            }

            let bottom = Value::Known(id);
            self.states.push(state);
            row.before = bottom;
            row.after = bottom;
            row.control = None;
        }
        self.expressions.insert(point, fact);
        self.parts = parts;
        Ok(())
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod boundaries;

#[cfg(test)]
mod places;
