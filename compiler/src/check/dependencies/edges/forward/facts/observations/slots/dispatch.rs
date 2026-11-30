use super::*;
use crate::check::dependencies::{SequenceSource, bodies::completion::Shape};

mod entries;
mod reads;

impl Checker {
    pub(super) fn scalar_dispatch_slots<'a>(
        &mut self,
        reports: &'a Reports,
        graph: &graph::Graph<'_>,
        observations: &mut Observations<'a, '_>,
        span: Span,
        parts: &mut usize,
    ) -> Result<()> {
        if self.dispatch_ops.is_empty() {
            return Ok(());
        }
        if reports.results.len() > MAX_EDGES || !self.flow.spend(reports.results.len() + 1) {
            return Err(budget(span));
        }
        self.record_dispatch_entries(reports, graph, observations, span, parts)?;
        let count = observations.records.len();
        for (&block, &(owner, ref result)) in &reports.results {
            let Some(point) = result.dispatch else {
                continue;
            };
            if !self.flow.spend(12) {
                return Err(budget(span));
            }
            let source = reports.effects.get(&point).ok_or_else(|| invalid(span))?;
            let (reported, Effect::Dispatch(op)) = source else {
                return Err(invalid(span));
            };
            if *reported != owner
                || op.block != block
                || op.initialized != graph.nodes.contains_key(&Port::Operation(point))
                || op.result != graph.nodes.contains_key(&Port::Normal(point))
            {
                return Err(invalid(span));
            }
            let body = self.bodies.get(&block).ok_or_else(|| invalid(span))?;
            let entry = observations.record_inputs.get(&block);
            let record_result = matches!(body.completion.result, Shape::Record { .. });
            if !record_result && (entry.is_none() || body.scalar.is_none()) {
                continue;
            }
            let Some(scalar) = self.scalar_scope_type(block, span)? else {
                continue;
            };
            self.validate_result_report(reports, block, owner, result, span)?;
            if let Some(entry) = entry {
                if entry.point != point || entry.record.owner != owner {
                    return Err(invalid(span));
                }
            } else if matches!(op.receiver, Shape::Record { .. })
                || !self.scalar_dispatch_receiver(reports, point, block, owner, span)?
                || !self.scalar_dispatch_prefix(graph, point, block, owner, span)?
            {
                continue;
            }
            if !self.scalar_dispatch_end(graph, point, block, owner, span)? {
                continue;
            }
            let control = match entry {
                Some(entry) => entry.control,
                None => super::super::super::super::controls::dependency(
                    point,
                    owner,
                    op.control,
                    &self.points,
                    &self.branch_inputs,
                    &mut self.flow,
                )
                .map_err(|error| error.diagnostic("scalar-dispatch", span))?,
            };
            let scope = scopes::Scope {
                owner,
                parent: Some(point),
                scalar,
                normal: true,
                result: true,
                control,
            };
            let operation = Port::Operation(point);
            let normal = Port::Normal(point);
            if observations.records.contains_key(&point)
                || observations.scopes.contains_key(&block)
                || observations.forwarded.contains_key(&operation)
                || observations.logical.contains_key(&operation)
                || observations.forwarded.contains_key(&normal)
                || observations.logical.contains_key(&normal)
                || observations.sources.contains_key(&normal)
            {
                return Err(invalid(span));
            }
            *parts = parts
                .checked_sub(2 + usize::from(entry.is_none()))
                .ok_or_else(|| budget(span))?;
            self.insert_scalar_slot(graph, block, scope, &mut observations.slots, span, parts)?;
            if entry.is_none() && observations.sources.insert(operation, source).is_some() {
                return Err(invalid(span));
            }
            observations.scopes.insert(block, scope);
            if record_result {
                observations.records.insert(point, block);
            } else {
                observations.forwarded.insert(
                    normal,
                    Forward {
                        owner,
                        input: Port::BlockResult(block),
                        control: false,
                    },
                );
            }
        }
        if observations.records.len() != count || !observations.record_inputs.is_empty() {
            self.scalar_dispatch_reads(reports, graph, observations, span, parts)?;
        }
        Ok(())
    }

    pub(self) fn scalar_dispatch_prefix(
        &mut self,
        graph: &graph::Graph<'_>,
        point: PointId,
        block: hir::BlockId,
        owner: usize,
        span: Span,
    ) -> Result<bool> {
        if !self.flow.spend(12) {
            return Err(budget(span));
        }
        let [entry_edge, receiver, init, ..] = self.dispatch_ops[&point].edges.as_slice() else {
            return Ok(false);
        };
        let links = [*entry_edge, *receiver, *init];
        let first = self.dispatch_ops[&point].edges.get(3).copied();
        let Some(entry) = graph.nodes.get(&Port::BlockEntry(block)) else {
            return Ok(false);
        };
        if !self.flow.spend(entry.incoming.len() + 1) {
            return Err(budget(span));
        }
        if entry.incoming.iter().any(|input| {
            graph
                .edges
                .get(input.edge)
                .is_some_and(|(_, edge)| edge.route == Route::Backedge)
        }) {
            return Ok(false);
        }
        for edge in links {
            if !graph.nodes.contains_key(&edge.from) || !graph.nodes.contains_key(&edge.to) {
                return Ok(false);
            }
            self.scalar_scope_edges(graph, owner, edge.to, Family::Dispatch, &[edge], span)?;
        }
        if let Some(first) = first
            && first.from == Port::Operation(point)
            && matches!(first.to, Port::Entry(_))
        {
            self.scalar_scope_edges(graph, owner, first.to, Family::Dispatch, &[first], span)?;
        }
        Ok(true)
    }

    pub(self) fn scalar_dispatch_end(
        &mut self,
        graph: &graph::Graph<'_>,
        point: PointId,
        block: hir::BlockId,
        owner: usize,
        span: Span,
    ) -> Result<bool> {
        if !self.flow.spend(4) {
            return Err(budget(span));
        }
        let [_, _, _, first, end] = self.dispatch_ops[&point].edges.as_slice() else {
            return Ok(false);
        };
        let end = *end;
        let Ok(ends) =
            <[Edge; 3]>::try_from(self.endpoints[&SequenceSource::Block(block)].as_slice())
        else {
            return Ok(false);
        };
        if !matches!(first.to, Port::Entry(_))
            || !graph.nodes.contains_key(&first.to)
            || !graph.nodes.contains_key(&end.from)
            || !graph.nodes.contains_key(&end.to)
        {
            return Ok(false);
        }
        self.scalar_scope_edges(graph, owner, end.to, Family::Dispatch, &[end], span)?;
        for port in [Port::BlockNormal(block), Port::BlockResult(block)] {
            if !graph.nodes.contains_key(&port) {
                return Ok(false);
            }
            self.scalar_scope_edges(graph, owner, port, Family::Endpoint, &ends, span)?;
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests;
