use super::*;
use crate::check::dependencies::{BinaryClass, ScalarKind, bodies::Scalar as ScalarType};
use domain::Values;
use std::cmp::Ordering;

impl Snapshots {
    pub(super) fn comparison_expression(
        &mut self,
        point: PointId,
        input: &observations::Comparison<'_>,
        flow: &mut Flow,
        span: Span,
    ) -> Result<Option<bool>> {
        if !flow.spend(36) {
            return Err(budget(span));
        }
        let (owner, Effect::Binary(op)) = input.source else {
            return Err(invalid(span));
        };
        let [left, right] = op.inputs;
        let operation = Port::Operation(point);
        if input.point != point
            || !op.direct_scalar_comparison()
            || !op.result
            || left == right
            || op.inputs.contains(&point)
            || op.operation != self.rows.contains_key(&operation)
            || op.control && input.control != Some(true)
        {
            return Err(invalid(span));
        }
        let row = self.expression_history(*owner, operation, Port::Normal(point), span)?;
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
        let left = self.comparison_operand(*owner, left, span)?;
        let right = self.comparison_operand(*owner, right, span)?;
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
                    Some(compare(left, right, op.types.inputs[0], op.op, flow, span)?)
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

    pub(in super::super) fn comparison_operand(
        &self,
        owner: usize,
        point: PointId,
        span: Span,
    ) -> Result<Option<&Scalar>> {
        let row = self.rows.get(&Port::Normal(point));
        let fact = self.expressions.get(&point);
        if row.is_some_and(|row| row.owner != owner || row.before != row.after)
            || fact.is_some_and(|fact| fact.owner != owner || row.is_none())
        {
            return Err(invalid(span));
        }
        let Some(Value::Known(id)) = row.map(|row| row.after) else {
            return Ok(None);
        };
        let state = self.states.get(id).ok_or_else(|| invalid(span))?;
        if state.owner() != owner {
            return Err(invalid(span));
        }
        Ok(fact.and_then(|fact| fact.value.as_ref()))
    }
}

pub(in super::super) fn predicate(op: &str, span: Span) -> Result<(Ordering, bool)> {
    Ok(match op {
        "==" => (Ordering::Equal, false),
        "!=" => (Ordering::Equal, true),
        "<" => (Ordering::Less, false),
        ">=" => (Ordering::Less, true),
        ">" => (Ordering::Greater, false),
        "<=" => (Ordering::Greater, true),
        _ => return Err(invalid(span)),
    })
}

pub(super) fn compare(
    left: &Scalar,
    right: &Scalar,
    ty: BinaryClass,
    op: &str,
    flow: &mut Flow,
    span: Span,
) -> Result<Domain> {
    let (order, negate) = predicate(op, span)?;
    let same = left.origin.is_some() && left.origin == right.origin;
    let (yes, no) = match ty {
        BinaryClass::Scalar(ScalarKind::Int { bits, signed })
        | BinaryClass::NullableInt { bits, signed } => {
            let scalar = ScalarType {
                kind: ScalarKind::Int { bits, signed },
                nullable: matches!(ty, BinaryClass::NullableInt { .. }),
            };
            integer_pairs(&left.domain, &right.domain, scalar, order, same, flow, span)?
        }
        BinaryClass::Scalar(ScalarKind::Bool) | BinaryClass::NullableBool
            if order == Ordering::Equal =>
        {
            let nullable = ty == BinaryClass::NullableBool;
            let left = alternatives(&left.domain, nullable, span)?;
            let right = alternatives(&right.domain, nullable, span)?;
            let different =
                !same && left != 0 && right != 0 && (left != right || !left.is_power_of_two());
            (left & right != 0, different)
        }
        _ => return Err(invalid(span)),
    };
    let (yes, no) = if negate { (no, yes) } else { (yes, no) };
    Ok(match (yes, no) {
        (true, true) => Domain {
            values: Some(Values::Bool(3)),
            null: false,
        },
        (true, false) => Domain::boolean(true),
        (false, true) => Domain::boolean(false),
        (false, false) => Domain::BOTTOM,
    })
}

pub(super) fn integer_pairs(
    left: &Domain,
    right: &Domain,
    ty: ScalarType,
    order: Ordering,
    same: bool,
    flow: &mut Flow,
    span: Span,
) -> Result<(bool, bool)> {
    if ty.nullable && order != Ordering::Equal {
        return Err(invalid(span));
    }
    let declared = Domain::from_scalar(ty, flow, span)?.ok_or_else(|| invalid(span))?;
    if !left.fits(&declared, flow, span)? || !right.fits(&declared, flow, span)? {
        return Err(invalid(span));
    }
    let pairs = match (&left.values, &right.values) {
        (Some(Values::Int(a)), Some(Values::Int(b))) => a.compare(b, order, same, flow, span)?,
        (None, _) | (_, None) => (false, false),
        _ => return Err(invalid(span)),
    };
    if !ty.nullable {
        return Ok(pairs);
    }
    let (equal, different) = pairs;
    let both_null = left.null && right.null;
    let mixed = (left.null && right.values.is_some()) || (right.null && left.values.is_some());
    Ok((equal || both_null, different || (!same && mixed)))
}

pub(super) fn alternatives(domain: &Domain, nullable: bool, span: Span) -> Result<u8> {
    if domain.null && !nullable {
        return Err(invalid(span));
    }
    let values = match &domain.values {
        None => 0,
        Some(Values::Bool(values @ 1..=3)) => *values,
        _ => return Err(invalid(span)),
    };
    Ok(values | (u8::from(domain.null) << 2))
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod ordering;
