use super::*;
use comparisons::alternatives;
use domain::Values;

impl Snapshots {
    pub(super) fn negation_expression(
        &mut self,
        point: PointId,
        input: &observations::Negation<'_>,
        flow: &mut Flow,
        span: Span,
    ) -> Result<Option<bool>> {
        if !flow.spend(20) {
            return Err(budget(span));
        }
        let (owner, Effect::Unary(op)) = input.source else {
            return Err(invalid(span));
        };
        let operation = Port::Operation(point);
        if input.point != point
            || op.boolean_not_operand(point) != Some(Port::Normal(op.input))
            || !op.result
            || op.input == point
            || op.operation != self.rows.contains_key(&operation)
            || op.control && input.control != Some(true)
        {
            return Err(invalid(span));
        }
        let row = self.expression_history(*owner, operation, Port::Normal(point), span)?;
        if op.operation {
            self.expression_history(*owner, Port::Normal(op.input), operation, span)?;
        }
        let entry = Port::Entry(op.input);
        let entered = if self.rows.contains_key(&entry) {
            let entry = self.expression_history(*owner, Port::Entry(point), entry, span)?;
            matches!(entry.after, Value::Known(_))
        } else {
            false
        };
        let operand = self.scalar_operand(*owner, Port::Normal(op.input), span)?;
        let control = history::combine(input.control, row.control);
        let mut control = history::combine(control, operand.map(|value| value.control));
        let domain = match row.after {
            Value::Missing => None,
            Value::Known(id) => {
                let state = self.states.get(id).ok_or_else(|| invalid(span))?;
                if state.owner() != *owner {
                    return Err(invalid(span));
                }
                if state.reach == FALSE {
                    Some(Domain::BOTTOM)
                } else if let (true, Some(value), Some(_)) = (entered, operand, control) {
                    let bits = alternatives(&value.domain, false, span)?;
                    let inverse = (bits >> 1) | ((bits & 1) << 1);
                    Some(Domain {
                        values: (inverse != 0).then_some(Values::Bool(inverse)),
                        null: false,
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
            control: control == Some(true),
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
mod tests;

#[cfg(test)]
mod boundaries;
