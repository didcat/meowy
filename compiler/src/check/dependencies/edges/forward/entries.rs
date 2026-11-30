use super::{walk::Walk, *};

mod locals;

pub(crate) const MAX_ENTRIES: usize = crate::flow::MAX_NODES;
pub(crate) const MAX_REPORT_ITEMS: usize = MAX_EDGES * 3 + MAX_ENTRIES * 2;

#[derive(Debug)]
pub(crate) struct Reports {
    pub(crate) index: ForwardIndex,
    pub(crate) locals: usize,
    pub(crate) signatures: super::signatures::Index,
    pub(crate) eligible: std::collections::BTreeSet<crate::hir::LocalId>,
    pub(crate) initializers: super::initializers::Initializers,
    pub(crate) shared_initializers: super::initializers::shared::Index,
    pub(crate) receivers: super::receivers::Receivers,
    pub(crate) record_receivers: BTreeMap<PointId, super::receivers::Record>,
    pub(crate) entries: BTreeMap<usize, (crate::hir::BlockId, Walk)>,
    pub(crate) effects: super::effects::Effects,
    pub(crate) arguments: super::arguments::Arguments,
    pub(crate) argument_sources: super::arguments::sources::Sources,
    pub(crate) argument_walk: super::results::inputs::graph::Walk,
    pub(crate) parts: usize,
    pub(crate) blocks: super::blocks::Blocks,
    pub(crate) results: super::results::Results,
    pub(crate) consumers: super::consumers::Index,
    pub(crate) slot_uses: super::consumers::Uses,
    pub(crate) candidate_inputs: super::results::inputs::Inputs,
    pub(crate) candidate_walk: super::results::inputs::graph::Walk,
    pub(crate) field_results: super::consumers::Uses,
    pub(crate) direct_sources: super::results::inputs::direct::Directs,
    pub(crate) expanded_walk: super::results::inputs::graph::Walk,
    pub(crate) calls: super::calls::CallGraph,
    pub(crate) groups: super::calls::Components,
    pub(crate) condensed: super::calls::Condensed,
    pub(crate) order: Vec<usize>,
    pub(self) items: usize,
}

impl Checker {
    pub(crate) fn entry_reports(
        &mut self,
        program: &crate::hir::Program,
        span: Span,
    ) -> Result<Reports> {
        self.entry_reports_limited(program, span, MAX_ENTRIES, MAX_REPORT_ITEMS)
    }

    pub(self) fn entry_reports_limited(
        &mut self,
        program: &crate::hir::Program,
        span: Span,
        roots: usize,
        items: usize,
    ) -> Result<Reports> {
        let budget = || Diagnostic::unsupported("proof entry-report budget exhausted", span);
        let invalid = || Diagnostic::unsupported("proof entry-report owner mismatch", span);
        if program.functions.len() >= roots || !self.flow.spend(1) {
            return Err(budget());
        }
        let locals = self.report_local_count(program, span)?;
        let mut reports = Reports {
            index: self.forward_index(span)?,
            locals,
            signatures: super::signatures::Index::default(),
            eligible: std::collections::BTreeSet::new(),
            initializers: BTreeMap::new(),
            shared_initializers: BTreeMap::new(),
            receivers: BTreeMap::new(),
            record_receivers: BTreeMap::new(),
            entries: BTreeMap::new(),
            effects: BTreeMap::new(),
            arguments: BTreeMap::new(),
            argument_sources: BTreeMap::new(),
            argument_walk: super::results::inputs::graph::Walk::default(),
            parts: 0,
            blocks: BTreeMap::new(),
            results: BTreeMap::new(),
            consumers: BTreeMap::new(),
            slot_uses: BTreeMap::new(),
            candidate_inputs: BTreeMap::new(),
            candidate_walk: super::results::inputs::graph::Walk::default(),
            field_results: BTreeMap::new(),
            direct_sources: BTreeMap::new(),
            expanded_walk: super::results::inputs::graph::Walk::default(),
            calls: super::calls::CallGraph::default(),
            groups: super::calls::Components::default(),
            condensed: super::calls::Condensed::default(),
            order: Vec::new(),
            items: 0,
        };
        let entries = std::iter::once((None, program.body.id)).chain(
            program
                .functions
                .iter()
                .map(|function| (Some(function.id), function.body.id)),
        );
        for (function, block) in entries {
            if !self
                .flow
                .spend(reports.entries.len().checked_ilog2().unwrap_or(0) as usize * 2 + 3)
            {
                return Err(budget());
            }
            let owner = match function {
                Some(id) => id.checked_add(1).ok_or_else(invalid)?,
                None => 0,
            };
            let start = Port::BlockEntry(block);
            if reports.entries.contains_key(&owner) || self.port_owner(start, span)? != owner {
                return Err(invalid());
            }
            let walk =
                reports
                    .index
                    .walk_limited(start, &mut self.flow, span, items - reports.items)?;
            reports.items += walk.len();
            reports.entries.insert(owner, (block, walk));
        }
        reports.signatures = self.function_signatures(program, &reports, span)?;
        (reports.effects, reports.parts) = self.operation_effects_budgeted(&reports, span)?;
        reports.blocks = self.block_effects(&reports, span)?;
        (reports.results, reports.parts) = self.result_sources(&reports, span)?;
        reports.consumers = self.result_consumers(&reports, span)?;
        reports.eligible = self.eligible_locals(program, &reports, span)?;
        reports.initializers = self.binding_initializers(program, &reports, span)?;
        (reports.shared_initializers, reports.parts) =
            self.shared_initializers(program, &reports, span, MAX_EDGES, reports.parts)?;
        (reports.receivers, reports.parts) =
            self.receiver_index(program, &reports, span, MAX_EDGES, reports.parts)?;
        (reports.record_receivers, reports.parts) =
            self.record_receiver_index(program, &reports, span, reports.parts)?;
        reports.slot_uses = self.slot_uses(&reports, span)?;
        (reports.candidate_inputs, reports.parts) = self.candidate_inputs(&reports, span)?;
        (reports.candidate_walk, reports.parts) = self.candidate_walk_report(&reports, span)?;
        (reports.field_results, reports.parts) = self.field_results(&reports, span)?;
        (reports.direct_sources, reports.parts) = self.direct_sources(&reports, span)?;
        (reports.expanded_walk, reports.parts) = self.direct_walk_report(&reports, span)?;
        reports.calls = self.call_graph(&reports, span)?;
        reports.groups = reports.calls.components(&mut self.flow, span)?;
        reports.condensed = reports
            .calls
            .condense(&reports.groups, &mut self.flow, span)?;
        reports.order = reports.condensed.analysis_order(&mut self.flow, span)?;
        (reports.arguments, reports.parts) =
            self.call_arguments(&reports, span, MAX_EDGES, reports.parts)?;
        (reports.argument_sources, reports.parts) =
            self.argument_sources(&reports, span, MAX_EDGES, reports.parts)?;
        (reports.argument_walk, reports.parts) =
            self.argument_walk_report(&reports, span, reports.parts)?;
        reports.parts = self.qualify_call_forests(&reports, span, reports.parts)?;
        Ok(reports)
    }
}

#[cfg(test)]
pub(super) mod tests;

#[cfg(test)]
mod signatures;
