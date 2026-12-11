use super::*;

impl Checker {
    pub(super) fn scalar_negation_observation<'a>(
        &mut self,
        graph: &graph::Graph<'_>,
        (point, source): (PointId, &'a (usize, Effect)),
        observations: &mut Observations<'a, '_>,
        span: Span,
        parts: &mut usize,
    ) -> Result<()> {
        if !self.flow.spend(6) {
            return Err(budget(span));
        }
        let (owner, Effect::Unary(op)) = source else {
            return Err(invalid(span));
        };
        let operation = Port::Operation(point);
        let result = Port::Normal(point);
        if !op.direct_boolean_not()
            || op.input == point
            || op.operation != graph.nodes.contains_key(&operation)
            || op.result != graph.nodes.contains_key(&result)
        {
            return Err(invalid(span));
        }
        for (from, to) in [
            (Port::Entry(point), Port::Entry(op.input)),
            (Port::Normal(op.input), operation),
            (operation, result),
        ] {
            self.scalar_scope_edges(
                graph,
                *owner,
                to,
                Family::Unary,
                &[Edge::new(from, to, Route::Next)],
                span,
            )?;
        }
        if !op.operation {
            return Ok(());
        }
        if observations.sources.contains_key(&operation)
            || observations.forwarded.contains_key(&operation)
        {
            return Err(invalid(span));
        }
        let left = parts.checked_sub(1).ok_or_else(|| budget(span))?;
        observations.sources.insert(operation, source);
        *parts = left;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
