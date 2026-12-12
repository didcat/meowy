use super::*;

impl Domain {
    pub(in super::super) fn checked_integer(
        &self,
        other: &Self,
        op: &str,
        kind: ScalarKind,
        flow: &mut Flow,
        span: Span,
    ) -> Result<Self> {
        let apply: fn(i128, i128) -> Option<i128> = match op {
            "+" => i128::checked_add,
            "-" => i128::checked_sub,
            "*" => i128::checked_mul,
            "/" => i128::checked_div,
            "%" => i128::checked_rem,
            _ => return Err(invalid(span)),
        };
        let ScalarKind::Int { bits, signed } = kind else {
            return Err(invalid(span));
        };
        let left = self.integer_operand(bits, signed, flow, span)?;
        let right = other.integer_operand(bits, signed, flow, span)?;
        let (Some((left, bounds)), Some((right, _))) = (left, right) else {
            return Ok(Self::BOTTOM);
        };
        let (min, max) = bounds.bounds();

        let values = match (left, right) {
            (Integers::Set(left), Integers::Set(right)) => Integers::map_pairs(
                left,
                right,
                |a, b| apply(a, b).filter(|value| (min..=max).contains(value)),
                flow,
                span,
            )?,
            _ if matches!(op, "/" | "%") => Some(bounds),
            _ => {
                let corners = if op == "*" { 4 } else { 2 };
                if !flow.spend(corners) {
                    return Err(budget(span));
                }

                let (a, b) = left.bounds();
                let (c, d) = right.bounds();
                let (low, high) = match op {
                    "-" => (a - d, b - c),
                    "*" => {
                        let [ac, ad, bc, bd] = [
                            a.saturating_mul(c),
                            a.saturating_mul(d),
                            b.saturating_mul(c),
                            b.saturating_mul(d),
                        ];
                        (ac.min(ad).min(bc.min(bd)), ac.max(ad).max(bc.max(bd)))
                    }
                    _ => (a + c, b + d),
                };

                Integers::interval(low.max(min), high.min(max), flow, span)?
            }
        };
        Ok(Self {
            values: values.map(Values::Int),
            null: false,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::negation::integer_domain;
    use super::*;

    #[test]
    pub(crate) fn integer_addition_discards_overflowing_pairs_at_each_width() {
        let mut flow = Flow::default();
        let span = Span::default();
        for bits in [8, 16, 32, 64] {
            let half = 1i128 << (bits - 1);
            let max = 2 * half - 1;
            for (signed, left, right, expected) in [
                (true, [-half, half - 1], [-1, 1], [-half + 1, half - 2]),
                (false, [max - 2, max], [1, 2], [max - 1, max]),
            ] {
                let kind = ScalarKind::Int { bits, signed };
                let left = integer_domain(Integers::Set(left.to_vec()));
                let right = integer_domain(Integers::Set(right.to_vec()));
                assert_eq!(
                    left.checked_integer(&right, "+", kind, &mut flow, span)
                        .unwrap(),
                    integer_domain(Integers::Set(expected.to_vec())),
                    "{bits} bits, signed={signed}"
                );
            }
        }
    }

    #[test]
    pub(crate) fn integer_addition_canonicalizes_successful_sets_and_interval_hulls() {
        let mut flow = Flow::default();
        let span = Span::default();
        let byte = ScalarKind::Int {
            bits: 8,
            signed: false,
        };
        let signed_byte = ScalarKind::Int {
            bits: 8,
            signed: true,
        };
        let set = integer_domain(Integers::Set((0..16).collect()));
        let offsets = integer_domain(Integers::Set(vec![0, 32]));
        let interval = integer_domain(Integers::Interval(0, 31));
        let high = integer_domain(Integers::Set(vec![247]));
        let low = integer_domain(Integers::Interval(-128, -112));
        let negative = integer_domain(Integers::Interval(-20, -4));

        for (kind, left, right, expected) in [
            (
                byte,
                &set,
                &offsets,
                integer_domain(Integers::Interval(0, 47)),
            ),
            (
                byte,
                &interval,
                &high,
                integer_domain(Integers::Set((247..=255).collect())),
            ),
            (
                signed_byte,
                &low,
                &negative,
                integer_domain(Integers::Set((-128..=-116).collect())),
            ),
            (signed_byte, &low, &low, Domain::BOTTOM),
            (byte, &Domain::BOTTOM, &interval, Domain::BOTTOM),
        ] {
            assert_eq!(
                left.checked_integer(right, "+", kind, &mut flow, span)
                    .unwrap(),
                expected
            );
            assert_eq!(
                right
                    .checked_integer(left, "+", kind, &mut flow, span)
                    .unwrap(),
                expected
            );
        }
    }

    #[test]
    pub(crate) fn checked_integer_arithmetic_validates_both_operands_before_calculating() {
        let mut flow = Flow::default();
        let span = Span::default();
        let kind = ScalarKind::Int {
            bits: 8,
            signed: false,
        };
        let good = integer_domain(Integers::Set(vec![7]));
        for bad in [
            Domain::NULL,
            Domain::boolean(false),
            integer_domain(Integers::Set(vec![256])),
        ] {
            for (left, right) in [(&bad, &good), (&good, &bad), (&Domain::BOTTOM, &bad)] {
                for op in ["+", "-", "*", "/", "%"] {
                    assert!(
                        left.checked_integer(right, op, kind, &mut flow, span)
                            .unwrap_err()
                            .message
                            .contains("identity")
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod division;
#[cfg(test)]
mod multiplication;
#[cfg(test)]
mod remainder;
#[cfg(test)]
mod subtraction;
