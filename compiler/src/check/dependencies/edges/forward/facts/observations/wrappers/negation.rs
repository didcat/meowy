use super::*;
use crate::check::dependencies::UnaryKind;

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
        let operand = op.negation_operand(point).ok_or_else(|| invalid(span))?;
        let projection = Port::Projection { point, step: 0 };
        if op.input == point
            || op.projected != graph.nodes.contains_key(&projection)
            || op.operation != graph.nodes.contains_key(&operation)
            || op.result != graph.nodes.contains_key(&result)
        {
            return Err(invalid(span));
        }
        let completion = if op.checked {
            Route::Checked
        } else {
            Route::Next
        };
        for (from, to, route) in [
            (Port::Entry(point), Port::Entry(op.input), Route::Next),
            (operand, operation, Route::Next),
            (operation, result, completion),
        ] {
            self.scalar_scope_edges(
                graph,
                *owner,
                to,
                Family::Unary,
                &[Edge::new(from, to, route)],
                span,
            )?;
        }
        if !self.flow.spend(8) {
            return Err(budget(span));
        }
        if op.primary {
            self.scalar_scope_edges(
                graph,
                *owner,
                projection,
                Family::Unary,
                &[Edge::new(Port::Normal(op.input), projection, Route::Next)],
                span,
            )?;
            let Some(primary) = observations.primaries.get(&projection) else {
                return Ok(());
            };
            if !op.projected
                || primary.owner != *owner
                || primary.input != op.input
                || primary.control != op.control
            {
                return Err(invalid(span));
            }
        }
        if observations.negations.contains_key(&point)
            || observations.binary_results.contains_key(&point)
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
            let control = super::super::super::super::controls::dependency(
                point,
                *owner,
                op.control,
                &self.points,
                &self.branch_inputs,
                &mut self.flow,
            )
            .map_err(|error| {
                let kind = match op.op {
                    UnaryKind::Not => "boolean negation",
                    UnaryKind::Negate => "integer negation",
                    UnaryKind::BitsNot => "bitwise complement",
                    UnaryKind::Stopped => "unary operation",
                };
                error.diagnostic(kind, span)
            })?;
            observations.negations.insert(
                point,
                Negation {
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
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod signed;
