use super::*;

impl Integers {
    pub(in super::super::super) fn constrain(
        &self,
        value: i128,
        order: Ordering,
        matches: bool,
        flow: &mut Flow,
        span: Span,
    ) -> Result<Option<Self>> {
        if !flow.spend(self.weight().saturating_mul(3).saturating_add(4)) {
            return Err(budget(span));
        }
        if !self.valid() {
            return Err(invalid(span));
        }

        match self {
            Self::Set(values) => {
                let kept: Vec<_> = values
                    .iter()
                    .copied()
                    .filter(|n| (n.cmp(&value) == order) == matches)
                    .collect();

                Ok((!kept.is_empty()).then_some(Self::Set(kept)))
            }
            Self::Interval(low, high) => {
                let (low, high) = (*low, *high);
                let bounds = match (order, matches) {
                    (Ordering::Equal, true) => (low.max(value), high.min(value)),
                    (Ordering::Equal, false) if value == low => (low + 1, high),
                    (Ordering::Equal, false) if value == high => (low, high - 1),
                    (Ordering::Equal, false) => (low, high),
                    (Ordering::Less, true) if value > low => (low, high.min(value - 1)),
                    (Ordering::Greater, true) if value < high => (low.max(value + 1), high),
                    (Ordering::Less, false) => (low.max(value), high),
                    (Ordering::Greater, false) => (low, high.min(value)),
                    _ => return Ok(None),
                };

                Self::interval(bounds.0, bounds.1, flow, span)
            }
        }
    }
}

#[cfg(test)]
mod tests;
