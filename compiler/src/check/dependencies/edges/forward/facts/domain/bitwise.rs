use super::*;
use crate::foundation::BitOp;

impl Domain {
    pub(in super::super) fn bitwise_integer(
        &self,
        other: &Self,
        op: BitOp,
        kind: ScalarKind,
        flow: &mut Flow,
        span: Span,
    ) -> Result<Self> {
        let apply: fn(i128, i128) -> i128 = match op {
            BitOp::And => |a, b| a & b,
            BitOp::Or => |a, b| a | b,
            BitOp::Xor => |a, b| a ^ b,
            BitOp::Not => return Err(invalid(span)),
        };
        if !matches!(kind, ScalarKind::Int { .. }) {
            return Err(invalid(span));
        }
        let full = Self::scalar(kind, flow, span)?.ok_or_else(|| invalid(span))?;
        if !self.fits(&full, flow, span)? || !other.fits(&full, flow, span)? {
            return Err(invalid(span));
        }

        let (left, right) = match (&self.values, &other.values) {
            (None, _) | (_, None) => return Ok(Self::BOTTOM),
            (Some(Values::Int(Integers::Set(left))), Some(Values::Int(Integers::Set(right)))) => {
                (left, right)
            }
            (Some(Values::Int(_)), Some(Values::Int(_))) => return Ok(full),
            _ => return Err(invalid(span)),
        };
        let count = left.len() * right.len();
        if !flow.spend(count) {
            return Err(budget(span));
        }

        let mut values = Vec::with_capacity(count);
        for &a in left {
            for &b in right {
                values.push(apply(a, b));
            }
        }
        Ok(Self {
            values: Integers::set(&values, flow, span)?.map(Values::Int),
            null: false,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::negation::integer_domain;
    use super::*;

    #[test]
    pub(crate) fn integer_bitwise_domains_keep_signed_and_unsigned_pairs_exact() {
        let mut flow = Flow::default();
        let span = Span::default();
        for bits in [8, 16, 32, 64] {
            let half = 1i128 << (bits - 1);
            let max = 2 * half - 1;
            for (signed, left, right, op, expected) in [
                (
                    true,
                    [-half, -1],
                    [1, half - 1],
                    BitOp::And,
                    vec![0, 1, half - 1],
                ),
                (
                    true,
                    [-half, -1],
                    [1, half - 1],
                    BitOp::Or,
                    vec![-half + 1, -1],
                ),
                (
                    true,
                    [-half, -1],
                    [1, half - 1],
                    BitOp::Xor,
                    vec![-half, -half + 1, -2, -1],
                ),
                (false, [0, max], [1, half], BitOp::And, vec![0, 1, half]),
                (false, [0, max], [1, half], BitOp::Or, vec![1, half, max]),
                (
                    false,
                    [0, max],
                    [1, half],
                    BitOp::Xor,
                    vec![1, half - 1, half, max - 1],
                ),
            ] {
                let kind = ScalarKind::Int { bits, signed };
                let left = integer_domain(Integers::Set(left.to_vec()));
                let right = integer_domain(Integers::Set(right.to_vec()));
                assert_eq!(
                    left.bitwise_integer(&right, op, kind, &mut flow, span)
                        .unwrap(),
                    integer_domain(Integers::Set(expected)),
                    "{op:?}, {bits} bits, signed={signed}"
                );
            }
        }
    }

    #[test]
    pub(crate) fn integer_bitwise_domains_canonicalize_pair_images_and_use_full_intervals() {
        let mut flow = Flow::default();
        let span = Span::default();
        let kind = ScalarKind::Int {
            bits: 8,
            signed: false,
        };
        let set = integer_domain(Integers::Set((0..16).collect()));
        let mask = integer_domain(Integers::Set(vec![0, 32]));
        let interval = integer_domain(Integers::Interval(0, 31));
        let full = integer_domain(Integers::Interval(0, 255));

        for (left, right, op, expected) in [
            (&set, &set, BitOp::And, &set),
            (
                &set,
                &mask,
                BitOp::Xor,
                &integer_domain(Integers::Interval(0, 47)),
            ),
            (&interval, &mask, BitOp::And, &full),
            (&mask, &interval, BitOp::Or, &full),
            (&interval, &interval, BitOp::Xor, &full),
            (&interval, &Domain::BOTTOM, BitOp::Or, &Domain::BOTTOM),
        ] {
            assert_eq!(
                left.bitwise_integer(right, op, kind, &mut flow, span)
                    .unwrap(),
                *expected
            );
        }
    }

    #[test]
    pub(crate) fn integer_bitwise_domains_reject_invalid_operands_in_either_position() {
        let mut flow = Flow::default();
        let span = Span::default();
        let kind = ScalarKind::Int {
            bits: 8,
            signed: false,
        };
        let value = integer_domain(Integers::Set(vec![7]));
        let mut nullable = value.clone();
        nullable.null = true;

        for bad in [
            Domain::boolean(false),
            nullable,
            integer_domain(Integers::Set(vec![-1])),
            integer_domain(Integers::Interval(0, 256)),
            integer_domain(Integers::Set(vec![7, 7])),
        ] {
            for (left, right) in [(&bad, &value), (&value, &bad), (&Domain::BOTTOM, &bad)] {
                assert!(
                    left.bitwise_integer(right, BitOp::Xor, kind, &mut flow, span)
                        .unwrap_err()
                        .message
                        .contains("identity")
                );
            }
        }
    }
}
