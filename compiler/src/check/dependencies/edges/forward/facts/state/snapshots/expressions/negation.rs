use super::*;
use crate::check::dependencies::{ScalarKind, UnaryKind};
use comparisons::alternatives;
use domain::Values;

impl Snapshots {
    pub(super) fn negation_expression(
        &mut self,
        point: PointId,
        input: &observations::Negation<'_>,
        observations: &observations::Observations<'_, '_>,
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
        let port = op.negation_operand(point).ok_or_else(|| invalid(span))?;
        let projection = Port::Projection { point, step: 0 };
        if input.point != point
            || !op.result
            || op.input == point
            || op.projected != self.rows.contains_key(&projection)
            || op.operation != self.rows.contains_key(&operation)
            || op.control && input.control != Some(true)
        {
            return Err(invalid(span));
        }
        let row = self.expression_history(*owner, operation, Port::Normal(point), span)?;
        if op.operation {
            self.expression_history(*owner, port, operation, span)?;
        }
        let entry = Port::Entry(op.input);
        let entered = if self.rows.contains_key(&entry) {
            let entry = self.expression_history(*owner, Port::Entry(point), entry, span)?;
            matches!(entry.after, Value::Known(_))
        } else {
            false
        };
        let operand = self.scalar_operand(*owner, port, span)?;
        let operand = if op.primary {
            if !flow.spend(8) {
                return Err(budget(span));
            }
            let primary = observations
                .primaries
                .get(&port)
                .ok_or_else(|| invalid(span))?;
            if !op.projected
                || primary.owner != *owner
                || primary.input != op.input
                || primary.control != op.control
                || operand.is_some_and(|value| value.local.is_some() || value.version.is_some())
            {
                return Err(invalid(span));
            }
            self.expression_history(*owner, Port::Normal(op.input), port, span)?;
            let scope = observations.scopes.get(&primary.block);
            if scope.is_some_and(|scope| {
                scope.owner != *owner || scope.scalar.kind != op.ty || scope.scalar.nullable
            }) {
                return Err(invalid(span));
            }
            operand.filter(|_| scope.is_some())
        } else {
            operand
        };
        let control = history::combine(input.control, row.control);
        let operand_control = operand
            .filter(|value| !op.primary || value.domain != Domain::BOTTOM)
            .map(|value| value.control);
        let mut control = history::combine(control, operand_control);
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
                } else if let (true, Some(value), Some(dependent)) = (entered, operand, control) {
                    let domain = negate(op.op, op.ty, &value.domain, flow, span)?;
                    if op.checked && domain == Domain::BOTTOM {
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
            control: control == Some(true),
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

pub(super) fn negate(
    op: UnaryKind,
    kind: ScalarKind,
    value: &Domain,
    flow: &mut Flow,
    span: Span,
) -> Result<Domain> {
    match (op, kind) {
        (UnaryKind::Not, ScalarKind::Bool) => {
            let bits = alternatives(value, false, span)?;
            let inverse = (bits >> 1) | ((bits & 1) << 1);
            Ok(Domain {
                values: (inverse != 0).then_some(Values::Bool(inverse)),
                null: false,
            })
        }
        (UnaryKind::Negate, ScalarKind::Int { bits, signed: true }) => {
            value.negate_signed(bits, flow, span)
        }
        (UnaryKind::BitsNot, ScalarKind::Int { bits, signed }) => {
            value.complement_integer(bits, signed, flow, span)
        }
        _ => Err(invalid(span)),
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod boundaries;

#[cfg(test)]
mod projected;

#[cfg(test)]
mod signed;

#[cfg(test)]
mod complement;
