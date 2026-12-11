use super::*;

#[derive(Clone, Copy, Debug)]
pub(in super::super) struct BinaryResult<'a> {
    pub(in super::super) point: PointId,
    pub(in super::super) source: &'a (usize, Effect),
    pub(in super::super) control: Option<bool>,
}

impl Checker {
    pub(super) fn scalar_binary_observation<'a>(
        &mut self,
        graph: &graph::Graph<'_>,
        (point, source): (PointId, &'a (usize, Effect)),
        observations: &mut Observations<'a, '_>,
        span: Span,
        parts: &mut usize,
    ) -> Result<()> {
        let (owner, Effect::Binary(op)) = source else {
            return Err(invalid(span));
        };
        self.scalar_direct_binary_edges(graph, *owner, point, op.inputs, span)?;
        if !self.flow.spend(8) {
            return Err(budget(span));
        }
        let operation = Port::Operation(point);
        let result = Port::Normal(point);
        if observations.binary_results.contains_key(&point)
            || [operation, result].iter().any(|port| {
                observations.sources.contains_key(port)
                    || observations.forwarded.contains_key(port)
                    || observations.logical.contains_key(port)
            })
        {
            return Err(invalid(span));
        }
        let left = parts
            .checked_sub(usize::from(op.operation) + usize::from(op.result))
            .ok_or_else(|| budget(span))?;
        if op.result {
            let control = super::super::super::controls::dependency(
                point,
                *owner,
                op.control,
                &self.points,
                &self.branch_inputs,
                &mut self.flow,
            )
            .map_err(|error| {
                let kind = if let Some((bit, _)) = op.direct_integer_bitwise() {
                    bit.name()
                } else if op.plan.equality {
                    "scalar-equality"
                } else {
                    "scalar-ordering"
                };
                error.diagnostic(kind, span)
            })?;
            observations.binary_results.insert(
                point,
                BinaryResult {
                    point,
                    source,
                    control,
                },
            );
        }
        if op.operation {
            observations.sources.insert(operation, source);
        }
        *parts = left;
        Ok(())
    }

    pub(super) fn scalar_direct_binary_edges(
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
