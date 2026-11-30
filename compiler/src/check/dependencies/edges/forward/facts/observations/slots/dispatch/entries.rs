use super::*;

impl Checker {
    pub(super) fn scalar_dispatch_entries<'a>(
        &mut self,
        reports: &'a Reports,
        graph: &graph::Graph<'_>,
        observations: &mut Observations<'a, '_>,
        span: Span,
        parts: &mut usize,
    ) -> Result<()> {
        if reports.receivers.len() > MAX_EDGES || !self.flow.spend(reports.receivers.len() + 1) {
            return Err(budget(span));
        }
        for (&local, &(owner, point, shared)) in &reports.receivers {
            if !self.flow.spend(
                reports.effects.len().checked_ilog2().unwrap_or(0) as usize
                    + self.dispatch_ops.len().checked_ilog2().unwrap_or(0) as usize
                    + reports.record_receivers.len().checked_ilog2().unwrap_or(0) as usize
                    + 16,
            ) {
                return Err(budget(span));
            }
            let captured = self.dispatch_ops.get(&point).ok_or_else(|| invalid(span))?;
            if captured.local != local
                || captured.owner != owner
                || captured.shared_primary != shared
            {
                return Err(invalid(span));
            }
            let init = Port::Operation(point);
            let normal = Port::Normal(point);
            let has_record = reports.record_receivers.contains_key(&point);
            let Some(source) = reports.effects.get(&point) else {
                if has_record
                    || graph.nodes.contains_key(&init)
                    || graph.nodes.contains_key(&normal)
                {
                    return Err(invalid(span));
                }
                continue;
            };
            let (reported, Effect::Dispatch(op)) = source else {
                return Err(invalid(span));
            };
            if *reported != owner
                || !op.matches(captured)
                || has_record && !matches!(op.receiver, Shape::Record { .. })
                || op.initialized && !captured.input_normal
                || op.result && (!captured.input_normal || !op.normal)
                || op.initialized != graph.nodes.contains_key(&init)
                || op.result != graph.nodes.contains_key(&normal)
            {
                return Err(invalid(span));
            }
            if !op.initialized {
                continue;
            }
            let Some(receiver) =
                self.scalar_dispatch_receiver(reports, point, op.block, owner, span)?
            else {
                continue;
            };
            if !self.validate_dispatch_effect(reports, owner, init, span)? {
                return Err(invalid(span));
            }
            if !self.scalar_dispatch_prefix(graph, point, op.block, owner, span)? {
                continue;
            }
            let control = super::super::super::super::super::controls::dependency(
                point,
                owner,
                op.control,
                &self.points,
                &self.branch_inputs,
                &mut self.flow,
            )
            .map_err(|error| {
                error.diagnostic(
                    match receiver {
                        Receiver::Scalar(_) => "scalar-dispatch",
                        Receiver::Record(_) => "record-receiver",
                    },
                    span,
                )
            })?;
            let root = if op.normal {
                None
            } else {
                self.stopped_dispatch_root(reports, graph, point, owner, span)?
            };
            if observations.dispatch_inputs.contains_key(&op.block)
                || observations.sources.contains_key(&init)
                || observations.forwarded.contains_key(&init)
                || observations.logical.contains_key(&init)
                || root.is_some_and(|root| observations.stopped_roots.contains_key(&root))
            {
                return Err(invalid(span));
            }
            *parts = parts
                .checked_sub(2 + usize::from(root.is_some()))
                .ok_or_else(|| budget(span))?;
            let entry = DispatchEntry {
                point,
                source,
                receiver,
                control,
            };
            observations.dispatch_inputs.insert(op.block, entry);
            observations.sources.insert(init, source);
            if let Some(root) = root {
                observations.stopped_roots.insert(root, point);
            }
        }
        Ok(())
    }

    pub(self) fn stopped_dispatch_root(
        &mut self,
        reports: &Reports,
        graph: &graph::Graph<'_>,
        point: PointId,
        owner: usize,
        span: Span,
    ) -> Result<Option<hir::BlockId>> {
        let work = [
            reports.entries.len(),
            self.bodies.len(),
            self.region_edges.len(),
        ]
        .into_iter()
        .fold(12, |work, len| {
            work + len.checked_ilog2().unwrap_or(0) as usize
        });
        if !self.flow.spend(work) {
            return Err(budget(span));
        }
        let &(root, _) = reports.entries.get(&owner).ok_or_else(|| invalid(span))?;
        let source = &self.points[point];
        let Some(statement) = source.parent else {
            return Ok(None);
        };
        let parent = self.points.get(statement).ok_or_else(|| invalid(span))?;
        if source.block != Some(root) || parent.kind != PointKind::Stmt || parent.parent.is_some() {
            return Ok(None);
        }
        let body = self.bodies.get(&root).ok_or_else(|| invalid(span))?;
        let entry = graph
            .nodes
            .get(&Port::BlockEntry(root))
            .ok_or_else(|| invalid(span))?;
        if body.owner != owner
            || body.parent.is_some()
            || !body.completion.valid()
            || entry.site.owner != owner
            || entry.site.block != root
            || entry.site.span != body.span
            || body.span.start > body.span.end
        {
            return Err(invalid(span));
        }
        if body.completion.normal || !entry.incoming.is_empty() {
            return Ok(None);
        }
        let Some(edges) = self.region_edges.get(&statement).copied() else {
            return Ok(None);
        };
        if edges
            != [
                Edge::new(Port::Entry(statement), Port::Entry(point), Route::Next),
                Edge::new(Port::Normal(point), Port::Normal(statement), Route::Next),
            ]
            || parent.owner != owner
            || parent.block != Some(root)
            || !parent.complete
            || graph.nodes.contains_key(&Port::Normal(statement))
            || graph.nodes.contains_key(&Port::BlockResult(root))
        {
            return Err(invalid(span));
        }
        self.validate_result_layout(root, span)?;
        for edge in edges {
            self.scalar_completion_edge(reports, Family::Region, edge, span)?;
        }
        Ok(Some(root))
    }
}

#[cfg(test)]
mod tests;
