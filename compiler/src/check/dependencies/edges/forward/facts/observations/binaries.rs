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
        let operands = op.operand_ports(point);
        let completion = if op.plan.checked {
            Route::Checked
        } else {
            Route::Next
        };
        self.scalar_binary_edges(
            graph,
            (point, *owner),
            op.inputs,
            operands,
            completion,
            span,
        )?;
        let mut available = true;
        for (step, port) in operands.into_iter().enumerate() {
            if !op.plan.primary[step] {
                continue;
            }
            if !self.flow.spend(5) {
                return Err(budget(span));
            }
            if let Some(primary) = observations.primaries.get(&port) {
                if !op.projected[step]
                    || primary.owner != *owner
                    || primary.input != op.inputs[step]
                    || primary.control != op.control
                {
                    return Err(invalid(span));
                }
            } else {
                available = false;
            }
        }
        if !available {
            return Ok(());
        }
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
                let kind = if let Some((bit, _)) = op.integer_bitwise() {
                    bit.name()
                } else {
                    match op.op {
                        "+" => "integer-addition",
                        "-" => "integer-subtraction",
                        "*" => "integer-multiplication",
                        "/" => "integer-division",
                        "%" => "integer-remainder",
                        _ if op.plan.equality => "scalar-equality",
                        _ => "scalar-ordering",
                    }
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

    pub(super) fn scalar_binary_edges(
        &mut self,
        graph: &graph::Graph<'_>,
        (point, owner): (PointId, usize),
        [left, right]: [PointId; 2],
        [left_value, right_value]: [Port; 2],
        completion: Route,
        span: Span,
    ) -> Result<()> {
        let operation = Port::Operation(point);
        for (family, from, to, route) in [
            (
                Family::Binary,
                Port::Entry(point),
                Port::Entry(left),
                Route::Next,
            ),
            (
                Family::Sequence,
                left_value,
                Port::Entry(right),
                Route::Next,
            ),
            (Family::Binary, right_value, operation, Route::Next),
            (Family::Binary, operation, Port::Normal(point), completion),
        ] {
            self.scalar_scope_edges(
                graph,
                owner,
                to,
                family,
                &[Edge::new(from, to, route)],
                span,
            )?;
        }
        for (input, value) in [(left, left_value), (right, right_value)] {
            let normal = Port::Normal(input);
            if value != normal {
                self.scalar_scope_edges(
                    graph,
                    owner,
                    value,
                    Family::Binary,
                    &[Edge::new(normal, value, Route::Next)],
                    span,
                )?;
            }
        }
        Ok(())
    }
}
