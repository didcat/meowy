use super::*;

impl Checker {
    pub(super) fn record_dispatch_entries<'a>(
        &mut self,
        reports: &'a Reports,
        graph: &graph::Graph<'_>,
        observations: &mut Observations<'a, '_>,
        span: Span,
        parts: &mut usize,
    ) -> Result<()> {
        if reports.record_receivers.is_empty() {
            return Ok(());
        }
        if reports.record_receivers.len() > MAX_EDGES
            || !self.flow.spend(reports.record_receivers.len() + 1)
        {
            return Err(budget(span));
        }
        for (&point, record) in &reports.record_receivers {
            if !self
                .flow
                .spend(reports.effects.len().checked_ilog2().unwrap_or(0) as usize + 8)
            {
                return Err(budget(span));
            }
            let source = reports.effects.get(&point).ok_or_else(|| invalid(span))?;
            let (owner, Effect::Dispatch(op)) = source else {
                return Err(invalid(span));
            };
            let init = Port::Operation(point);
            if op.initialized != graph.nodes.contains_key(&init)
                || op.result != graph.nodes.contains_key(&Port::Normal(point))
            {
                return Err(invalid(span));
            }
            if !op.initialized {
                continue;
            }
            self.dispatch_result_body(reports, point, *owner, span)?;
            if !matches!(op.receiver, Shape::Record { .. }) {
                return Err(invalid(span));
            }
            if !self.scalar_dispatch_receiver(reports, point, op.block, *owner, span)?
                || !self.scalar_dispatch_prefix(graph, point, op.block, *owner, span)?
            {
                continue;
            }
            let control = super::super::super::super::super::controls::dependency(
                point,
                *owner,
                op.control,
                &self.points,
                &self.branch_inputs,
                &mut self.flow,
            )
            .map_err(|error| error.diagnostic("record-receiver", span))?;
            if observations.forwarded.contains_key(&init)
                || observations.logical.contains_key(&init)
            {
                return Err(invalid(span));
            }
            *parts = parts.checked_sub(2).ok_or_else(|| budget(span))?;
            let entry = RecordEntry {
                point,
                record,
                control,
            };
            if observations.record_inputs.insert(op.block, entry).is_some()
                || observations.sources.insert(init, source).is_some()
            {
                return Err(invalid(span));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
