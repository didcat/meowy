use super::*;
use crate::check::dependencies::edges::forward::effects::Effect;
use versions::Definition;

impl Checker {
    pub(in super::super::super) fn scalar_snapshots(
        &mut self,
        graph: &graph::Graph<'_>,
        orders: &schedule::Orders,
        entries: &Entries,
        observations: &observations::Observations<'_, '_>,
        span: Span,
        parts: usize,
    ) -> Result<Snapshots> {
        if !self.flow.spend(1) {
            return Err(budget(span));
        }
        if orders.len() != entries.len() {
            return Err(invalid(span));
        }
        let absent = &observations.completion.absent;
        if absent.len() > MAX_EDGES || !self.flow.spend(absent.len() * 3 + 1) {
            return Err(budget(span));
        }
        for (&port, &owner) in absent {
            if graph.nodes.contains_key(&port)
                || graph
                    .external
                    .get(&port)
                    .is_some_and(|site| site.owner != owner)
            {
                return Err(invalid(span));
            }
            self.scalar_port_site(port, owner, span)?;
        }
        let mut snapshots = self.scalar_entry_snapshots_with(
            graph,
            entries,
            Some(&observations.slots),
            span,
            parts,
        )?;
        for (&owner, order) in orders {
            if order.len() > MAX_EDGES
                || !self
                    .flow
                    .spend(entries.len().checked_ilog2().unwrap_or(0) as usize + 1)
            {
                return Err(budget(span));
            }
            let (entry, _) = entries.get(&owner).ok_or_else(|| invalid(span))?;
            if order.first() != Some(entry) {
                return Err(invalid(span));
            }
            for (position, &port) in order.iter().enumerate() {
                if !self.flow.spend(2) {
                    return Err(budget(span));
                }
                let node = graph.nodes.get(&port).ok_or_else(|| invalid(span))?;
                if node.site.owner != owner {
                    return Err(invalid(span));
                }
                if position == 0 {
                    continue;
                }
                let primary = if matches!(port, Port::Projection { .. }) {
                    if !self.flow.spend(1) {
                        return Err(budget(span));
                    }
                    observations.primaries.get(&port)
                } else {
                    None
                };
                let (before, mut control) =
                    snapshots.inputs(graph, port, Some(absent), &mut self.flow, span)?;
                let bottom = match before {
                    Value::Known(id) => snapshots.states[id].reach == FALSE,
                    Value::Missing => false,
                };
                let after = if let Port::Emission(id) = port {
                    if let Some(input) = observations.emissions.get(&id) {
                        control = history::combine(control, input.control);
                        snapshots.emit(
                            id,
                            before,
                            input,
                            observations.slots.get(&input.target),
                            &mut self.flow,
                            span,
                        )?
                    } else if let Some(forward) = observations.forwarded.get(&port) {
                        if forward.owner != owner || !matches!(forward.input, Port::Normal(_)) {
                            return Err(invalid(span));
                        }
                        control = history::combine(control, Some(forward.control));
                        before
                    } else if bottom {
                        before
                    } else {
                        Value::Missing
                    }
                } else if before == Value::Missing || bottom {
                    before
                } else if let Port::BlockEntry(block) = port {
                    match observations.slots.get(&block) {
                        Some(slot) => {
                            control = history::combine(control, slot.control);
                            snapshots.enter_slot(block, before, slot, &mut self.flow, span)?
                        }
                        None => {
                            if !self.flow.spend(1) {
                                return Err(budget(span));
                            }
                            let own = if let Some(entry) = observations.record_inputs.get(&block) {
                                if entry.record.owner != owner {
                                    return Err(invalid(span));
                                }
                                entry.control
                            } else {
                                let body = observations.completion.bodies.get(&block);
                                if body.is_some_and(|body| body.owner != owner) {
                                    return Err(invalid(span));
                                }
                                body.and_then(|body| body.control)
                            };
                            control = history::combine(control, own);
                            before
                        }
                    }
                } else if matches!(port, Port::Entry(_) | Port::Normal(_)) || primary.is_some() {
                    before
                } else if matches!(
                    port,
                    Port::Leave(_) | Port::BlockNormal(_) | Port::BlockResult(_)
                ) {
                    let (value, own) =
                        snapshots.completion(port, before, observations, &mut self.flow, span)?;
                    control = history::combine(control, own);
                    value
                } else {
                    if !self.flow.spend(1) {
                        return Err(budget(span));
                    }
                    if observations.sources.contains_key(&port) {
                        before
                    } else {
                        if !self.flow.spend(1) {
                            return Err(budget(span));
                        }
                        if observations.forwarded.contains_key(&port) {
                            before
                        } else if let Port::Operation(point) = port {
                            if !self.flow.spend(
                                observations.calls.map_or(0, |calls| {
                                    calls.len().checked_ilog2().unwrap_or(0) as usize
                                }) + 1,
                            ) {
                                return Err(budget(span));
                            }
                            if let Some(call) =
                                observations.calls.and_then(|calls| calls.get(&point))
                            {
                                if !self.flow.spend(2) {
                                    return Err(budget(span));
                                }
                                let source = observations.sources.get(&Port::Normal(point));
                                if source.is_some_and(|source| {
                                    source.0 != owner || !matches!(source.1, Effect::Call { .. })
                                }) {
                                    return Err(invalid(span));
                                }
                                control = history::combine(
                                    control,
                                    source.and_then(|_| {
                                        observations
                                            .call_controls
                                            .get(&Port::Normal(point))
                                            .copied()
                                            .flatten()
                                    }),
                                );
                                snapshots.call(
                                    before,
                                    call,
                                    observations.definitions,
                                    &mut self.flow,
                                    span,
                                )?
                            } else {
                                snapshots
                                    .storage(
                                        point,
                                        before,
                                        observations.definitions,
                                        &mut self.flow,
                                        span,
                                    )?
                                    .unwrap_or(Value::Missing)
                            }
                        } else {
                            Value::Missing
                        }
                    }
                };
                if bottom {
                    control = None;
                } else if after == Value::Missing {
                    control = history::combine(control, None);
                }
                snapshots.record(
                    port,
                    Row {
                        control,
                        owner,
                        before,
                        after,
                    },
                    &mut self.flow,
                    span,
                )?;
                if let Some(primary) = primary {
                    snapshots.primary_expression(
                        port,
                        primary,
                        observations,
                        &mut self.flow,
                        span,
                    )?;
                }
                if matches!(port, Port::Normal(_)) {
                    let own = snapshots.expression(port, observations, &mut self.flow, span)?;
                    if own != Some(false) {
                        let row = snapshots.rows.get_mut(&port).ok_or_else(|| invalid(span))?;
                        row.control = history::combine(row.control, own);
                    }
                    if !self.flow.spend(1) {
                        return Err(budget(span));
                    }
                    if let Some(input) = observations.guards.get(&port) {
                        snapshots.guard(port, input, &mut self.flow, span)?;
                    }
                }
            }
        }
        if snapshots.rows.len() != graph.nodes.len()
            || snapshots.guards.len() != observations.guards.len()
            || snapshots.emissions.len() != observations.emissions.len()
            || snapshots.projections.len() != observations.primaries.len()
        {
            return Err(invalid(span));
        }
        snapshots.definition_rows(observations.definitions, &mut self.flow, span)?;
        Ok(snapshots)
    }
}

impl Snapshots {
    pub(self) fn definition_rows(
        &self,
        definitions: &definitions::Definitions,
        flow: &mut Flow,
        span: Span,
    ) -> Result<()> {
        if definitions.declarations.len() > MAX_EDGES
            || definitions.writes.len() > MAX_EDGES
            || !flow.spend(definitions.declarations.len() + definitions.writes.len() + 1)
        {
            return Err(budget(span));
        }
        for location in definitions
            .declarations
            .values()
            .chain(definitions.writes.values())
        {
            if !flow.spend(3) {
                return Err(budget(span));
            }
            let row = self.rows.get(&location.port).ok_or_else(|| invalid(span))?;
            if row.owner != location.version.owner {
                return Err(invalid(span));
            }
            match location.version.definition {
                Definition::Parameter(_) => {
                    if !self.seeds.contains_key(&location.port) || location.normal.is_some() {
                        return Err(invalid(span));
                    }
                }
                Definition::Bind(point) | Definition::Write(point) => {
                    if location.port != Port::Operation(point) {
                        return Err(invalid(span));
                    }
                    if let Value::Known(id) = row.after {
                        let after = self.states.get(id).ok_or_else(|| invalid(span))?;
                        if after.owner() != row.owner {
                            return Err(invalid(span));
                        }
                        if after.reach == FALSE {
                            if row.before != row.after {
                                return Err(invalid(span));
                            }
                        } else {
                            if !flow.spend(after.cells.depth() + 2) {
                                return Err(budget(span));
                            }
                            if row.before == Value::Missing
                                || definitions
                                    .storage
                                    .get(&point)
                                    .or_else(|| {
                                        definitions
                                            .records
                                            .get(&point)
                                            .map(|record| &record.storage)
                                    })
                                    .is_none_or(|storage| storage.version != location.version)
                                || !matches!(after.get(location.version.local).map(|cell| &cell.data),
                                    Some(Data::Initialized { version: Some(version), .. })
                                        if *version == location.version)
                            {
                                return Err(invalid(span));
                            }
                        }
                    }
                    if let Some(normal) = location.normal {
                        if !flow.spend(1) {
                            return Err(budget(span));
                        }
                        if normal != Port::Normal(point)
                            || self
                                .rows
                                .get(&normal)
                                .is_none_or(|row| row.owner != location.version.owner)
                        {
                            return Err(invalid(span));
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
pub(super) mod tests;
