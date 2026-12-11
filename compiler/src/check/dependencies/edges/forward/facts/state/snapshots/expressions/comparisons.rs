use super::*;
use crate::check::dependencies::{BinaryClass, ScalarKind, bodies::Scalar as ScalarType};
use domain::Values;
use std::cmp::Ordering;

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
