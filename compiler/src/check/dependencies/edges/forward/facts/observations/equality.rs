use super::*;

impl Checker {
    pub(super) fn scalar_equality_edges(
        &mut self,
        graph: &graph::Graph<'_>,
        owner: usize,
        point: PointId,
        [left, right]: [PointId; 2],
        span: Span,
    ) -> Result<()> {
        let operation = Port::Operation(point);
        for (family, from, to) in [
            (Family::Binary, Port::Entry(point), Port::Entry(left)),
            (Family::Sequence, Port::Normal(left), Port::Entry(right)),
            (Family::Binary, Port::Normal(right), operation),
            (Family::Binary, operation, Port::Normal(point)),
        ] {
            self.scalar_scope_edges(
                graph,
                owner,
                to,
                family,
                &[Edge::new(from, to, Route::Next)],
                span,
            )?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
