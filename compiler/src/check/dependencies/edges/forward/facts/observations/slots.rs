use super::*;

mod dispatch;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(in super::super) struct Slot {
    pub(in super::super) owner: usize,
    pub(in super::super) declared: domain::Domain,
    pub(in super::super) control: Option<bool>,
}

impl Checker {
    pub(in super::super) fn scalar_slot_observations<'a, 'd>(
        &mut self,
        reports: &'a Reports,
        graph: &graph::Graph<'_>,
        mut observations: Observations<'a, 'd>,
        span: Span,
        parts: usize,
    ) -> Result<(Observations<'a, 'd>, usize)> {
        if observations.scopes.len() > MAX_EDGES || !self.flow.spend(observations.scopes.len() + 1)
        {
            return Err(budget(span));
        }
        let mut parts = parts.min(MAX_EDGES);
        for (&block, scope) in &observations.scopes {
            let scalar = self.scalar_scope_type(block, span)?;
            if !self.flow.spend(
                self.bodies.len().checked_ilog2().unwrap_or(0) as usize
                    + reports.blocks.len().checked_ilog2().unwrap_or(0) as usize
                    + 6,
            ) {
                return Err(budget(span));
            }
            let body = self.bodies.get(&block).ok_or_else(|| invalid(span))?;
            let (owner, observed) = reports.blocks.get(&block).ok_or_else(|| invalid(span))?;
            if scope.owner != *owner
                || scope.owner != body.owner
                || scope.parent != body.parent
                || scope.parent != observed.parent
                || Some(scope.scalar) != scalar
                || observed.scalar != body.scalar
                || observed.completion != body.completion
                || scope.normal != observed.normal
                || scope.result != observed.result
            {
                return Err(invalid(span));
            }
            self.validate_result_layout(block, span)?;
            self.insert_scalar_slot(
                graph,
                block,
                *scope,
                &mut observations.slots,
                span,
                &mut parts,
            )?;
        }
        self.scalar_dispatch_slots(reports, graph, &mut observations, span, &mut parts)?;
        Ok((observations, parts))
    }

    pub(self) fn insert_scalar_slot(
        &mut self,
        graph: &graph::Graph<'_>,
        block: hir::BlockId,
        scope: scopes::Scope,
        slots: &mut HashMap<hir::BlockId, Slot>,
        span: Span,
        parts: &mut usize,
    ) -> Result<()> {
        let port = Port::BlockEntry(block);
        let Some(node) = graph.nodes.get(&port) else {
            return Ok(());
        };
        if node.site != self.scalar_port_site(port, scope.owner, span)? {
            return Err(invalid(span));
        }
        let declared = scope.declared(&mut self.flow, span)?;
        *parts = parts
            .checked_sub(1 + declared.weight())
            .ok_or_else(|| budget(span))?;
        let slot = Slot {
            owner: scope.owner,
            declared,
            control: scope.control,
        };
        if slots.insert(block, slot).is_some() {
            return Err(invalid(span));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
