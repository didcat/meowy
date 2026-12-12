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
        let bitwise = op.integer_bitwise();
        let arithmetic = op.checked_integer();
        if input.point != point
            || (bitwise.is_none() && arithmetic.is_none() && !op.direct_scalar_comparison())
            || !op.result
            || left == right
            || op.inputs.contains(&point)
            || op.operation != self.rows.contains_key(&operation)
            || op.control && input.control != Some(true)
        {
            return Err(invalid(span));
        }
        let ports = op.operand_ports(point);
        let [left_port, right_port] = ports;
        let row = self.expression_history(*owner, operation, port, span)?;
        if op.operation {
            self.expression_history(*owner, right_port, operation, span)?;
        }
        let mut entered = true;
        for (from, to) in [
            (Port::Entry(point), Port::Entry(left)),
            (left_port, Port::Entry(right)),
        ] {
            if self.rows.contains_key(&to) {
                let entry = self.expression_history(*owner, from, to, span)?;
                entered &= matches!(entry.after, Value::Known(_));
            } else {
                entered = false;
            }
        }
        let mut control = history::combine(input.control, row.control);
        let mut operands = [None; 2];
        for (step, port) in ports.into_iter().enumerate() {
            let projected = op.plan.primary[step];
            let operand = if projected {
                if !flow.spend(8) {
                    return Err(budget(span));
                }
                let kind = arithmetic
                    .or(bitwise.map(|(_, kind)| kind))
                    .ok_or_else(|| invalid(span))?;
                let primary = observations
                    .primaries
                    .get(&port)
                    .ok_or_else(|| invalid(span))?;
                if !op.projected[step]
                    || primary.owner != *owner
                    || primary.input != op.inputs[step]
                    || primary.control != op.control
                {
                    return Err(invalid(span));
                }
                self.saved_primary_operand(port, primary, kind, observations, span)?
            } else {
                self.scalar_operand(*owner, port, span)?
            };
            operands[step] = operand;
            let own = operand
                .filter(|value| !(projected || op.plan.checked) || value.domain != Domain::BOTTOM)
                .map(|value| value.control);
            control = history::combine(control, own);
        }
        let mut stopped = None;
        let domain = match row.after {
            Value::Missing => None,
            Value::Known(id) => {
                let state = self.states.get(id).ok_or_else(|| invalid(span))?;
                if state.owner() != *owner {
                    return Err(invalid(span));
                }
                if state.reach == FALSE {
                    Some(Domain::BOTTOM)
                } else if let (true, [Some(left), Some(right)], Some(dependent)) =
                    (entered, operands, control)
                {
                    let domain = match (arithmetic, bitwise) {
                        (Some(kind), _) => {
                            left.domain
                                .checked_integer(&right.domain, op.op, kind, flow, span)?
                        }
                        (None, Some((bit, kind))) => {
                            left.domain
                                .bitwise_integer(&right.domain, bit, kind, flow, span)?
                        }
                        (None, None) => {
                            compare(left, right, op.types.inputs[0], op.op, flow, span)?
                        }
                    };
                    if op.plan.checked && domain == Domain::BOTTOM {
                        if dependent {
                            None
                        } else {
                            stopped = Some(state.restrict(FALSE, flow, span, self.room())?);
                            Some(domain)
                        }
                    } else {
                        Some(domain)
                    }
                } else {
                    None
                }
            }
        };
        if domain.is_none() || stopped.is_some() {
            control = history::combine(control, None);
        }
        let value = domain.map(|domain| Scalar {
            origin: (domain != Domain::BOTTOM).then_some(Origin::Expression(*owner, point)),
            domain,
            local: None,
            version: None,
            control: control.unwrap_or(!op.plan.checked),
        });
        self.record_expression_with_bottom(
            point,
            Fact {
                owner: *owner,
                value,
            },
            stopped,
            flow,
            span,
        )?;
        Ok(control)
    }
}

#[cfg(test)]
mod addition;

#[cfg(test)]
mod bitwise;

#[cfg(test)]
mod division;

#[cfg(test)]
mod multiplication;

#[cfg(test)]
mod remainder;

#[cfg(test)]
mod subtraction;
