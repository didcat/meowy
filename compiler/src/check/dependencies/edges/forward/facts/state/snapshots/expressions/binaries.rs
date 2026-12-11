use super::*;
use comparisons::compare;

impl Snapshots {
    pub(super) fn binary_expression(
        &mut self,
        point: PointId,
        input: &observations::BinaryResult<'_>,
        observations: &observations::Observations<'_, '_>,
        flow: &mut Flow,
        span: Span,
    ) -> Result<Option<bool>> {
        let port = Port::Normal(point);
        let operation = Port::Operation(point);
        if observations.sources.contains_key(&port)
            || observations.forwarded.contains_key(&port)
            || observations.logical.contains_key(&port)
            || observations.records.contains_key(&point)
            || observations
                .sources
                .get(&operation)
                .is_some_and(|source| !std::ptr::eq(*source, input.source))
        {
            return Err(invalid(span));
        }
        if !flow.spend(36) {
            return Err(budget(span));
        }
        let (owner, Effect::Binary(op)) = input.source else {
            return Err(invalid(span));
        };
        let [left, right] = op.inputs;
        let bitwise = op.direct_integer_bitwise();
        if input.point != point
            || (bitwise.is_none() && !op.direct_scalar_comparison())
            || !op.result
            || left == right
            || op.inputs.contains(&point)
            || op.operation != self.rows.contains_key(&operation)
            || op.control && input.control != Some(true)
        {
            return Err(invalid(span));
        }
        let row = self.expression_history(*owner, operation, port, span)?;
        if op.operation {
            self.expression_history(*owner, Port::Normal(right), operation, span)?;
        }
        let mut entered = true;
        for (from, to) in [
            (Port::Entry(point), Port::Entry(left)),
            (Port::Normal(left), Port::Entry(right)),
        ] {
            if self.rows.contains_key(&to) {
                let entry = self.expression_history(*owner, from, to, span)?;
                entered &= matches!(entry.after, Value::Known(_));
            } else {
                entered = false;
            }
        }
        let left = self.scalar_operand(*owner, Port::Normal(left), span)?;
        let right = self.scalar_operand(*owner, Port::Normal(right), span)?;
        let mut control = history::combine(input.control, row.control);
        for operand in [left, right] {
            control = history::combine(control, operand.map(|value| value.control));
        }
        let domain = match row.after {
            Value::Missing => None,
            Value::Known(id) => {
                let state = self.states.get(id).ok_or_else(|| invalid(span))?;
                if state.owner() != *owner {
                    return Err(invalid(span));
                }
                if state.reach == FALSE {
                    Some(Domain::BOTTOM)
                } else if let (true, Some(left), Some(right), Some(_)) =
                    (entered, left, right, control)
                {
                    Some(match bitwise {
                        Some((bit, kind)) => {
                            left.domain
                                .bitwise_integer(&right.domain, bit, kind, flow, span)?
                        }
                        None => compare(left, right, op.types.inputs[0], op.op, flow, span)?,
                    })
                } else {
                    None
                }
            }
        };
        if domain.is_none() {
            control = history::combine(control, None);
        }
        let value = domain.map(|domain| Scalar {
            origin: (domain != Domain::BOTTOM).then_some(Origin::Expression(*owner, point)),
            domain,
            local: None,
            version: None,
            control: control.unwrap_or(true),
        });
        self.record_expression(
            point,
            Fact {
                owner: *owner,
                value,
            },
            flow,
            span,
        )?;
        Ok(control)
    }
}

#[cfg(test)]
mod bitwise;
