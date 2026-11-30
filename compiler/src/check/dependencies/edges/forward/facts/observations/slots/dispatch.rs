use super::*;
use crate::check::dependencies::{
    SequenceSource,
    bodies::{Scalar, completion::Shape},
};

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
            if !matches!(body.completion.result, Shape::Record { .. }) {
                continue;
            }
            let Shape::Scalar(kind) = op.receiver else {
                continue;
            };
            if (Scalar {
                kind,
                nullable: false,
            })
            .shape()
            .is_none()
            {
                continue;
            }
            let Some(scalar) = self.scalar_scope_type(block, span)? else {
                continue;
            };
            self.validate_result_report(reports, block, owner, result, span)?;
            let Some(receiver) = reports.receivers.get(&op.local) else {
                continue;
            };
            if *receiver != (owner, point, None) {
                return Err(invalid(span));
            }
            if !op.initialized || !self.scalar_dispatch_edges(graph, point, block, owner, span)? {
                continue;
            }
            let control = super::super::super::super::controls::dependency(
                point,
                owner,
                op.control,
                &self.points,
                &self.branch_inputs,
                &mut self.flow,
            )
            .map_err(|error| error.diagnostic("scalar-dispatch", span))?;
            let scope = scopes::Scope {
                owner,
                parent: Some(point),
                scalar,
                normal: true,
                result: true,
                control,
            };
            let operation = Port::Operation(point);
            if observations.forwarded.contains_key(&operation)
                || observations.logical.contains_key(&operation)
                || observations.forwarded.contains_key(&Port::Normal(point))
                || observations.logical.contains_key(&Port::Normal(point))
                || observations.sources.contains_key(&Port::Normal(point))
            {
                return Err(invalid(span));
            }
            *parts = parts.checked_sub(3).ok_or_else(|| budget(span))?;
            self.insert_scalar_slot(graph, block, scope, &mut observations.slots, span, parts)?;
            if observations.scopes.insert(block, scope).is_some()
                || observations.records.insert(point, block).is_some()
                || observations.sources.insert(operation, source).is_some()
            {
                return Err(invalid(span));
            }
        }
        if observations.records.len() != count {
            self.scalar_dispatch_reads(reports, graph, observations, span, parts)?;
        }
        Ok(())
    }

    pub(self) fn scalar_dispatch_edges(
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
        let Ok(links) = <[Edge; 5]>::try_from(self.dispatch_ops[&point].edges.as_slice()) else {
            return Ok(false);
        };
        let Ok(ends) =
            <[Edge; 3]>::try_from(self.endpoints[&SequenceSource::Block(block)].as_slice())
        else {
            return Ok(false);
        };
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
