use super::{budget, invalid};
use crate::{ast::Span, check::Result, flow::Flow};
use std::cmp::Ordering;

mod constraints;

pub(super) const LIMIT: usize = 16;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(in super::super) enum Integers {
    Set(Vec<i128>),
    Interval(i128, i128),
}

impl Integers {
    pub(super) fn map_pairs(
        left: &[i128],
        right: &[i128],
        map: impl Fn(i128, i128) -> Option<i128>,
        flow: &mut Flow,
        span: Span,
    ) -> Result<Option<Self>> {
        let count = left.len() * right.len();
        if !flow.spend(count) {
            return Err(budget(span));
        }

        let mut values = Vec::with_capacity(count);
        for &a in left {
            for &b in right {
                if let Some(value) = map(a, b) {
                    values.push(value);
                }
            }
        }
        Self::set(&values, flow, span)
    }

    pub(super) fn set(values: &[i128], flow: &mut Flow, span: Span) -> Result<Option<Self>> {
        if values.len() <= 1 {
            if !flow.spend(values.len() + 1) {
                return Err(budget(span));
            }
            return Ok(values.first().map(|value| Self::Set(vec![*value])));
        }
        if !flow.spend(values.len().saturating_mul(LIMIT + 4).saturating_add(1)) {
            return Err(budget(span));
        }
        let Some(&first) = values.first() else {
            return Ok(None);
        };
        let (low, high) = values.iter().fold((first, first), |(low, high), value| {
            (low.min(*value), high.max(*value))
        });
        let mut set = Vec::with_capacity(values.len().min(LIMIT));
        for value in values {
            if let Err(index) = set.binary_search(value) {
                if set.len() == LIMIT {
                    return Self::interval(low, high, flow, span);
                }
                set.insert(index, *value);
            }
        }
        Ok(Some(Self::Set(set)))
    }

    pub(super) fn interval(
        low: i128,
        high: i128,
        flow: &mut Flow,
        span: Span,
    ) -> Result<Option<Self>> {
        if !flow.spend(1) {
            return Err(budget(span));
        }
        if low > high {
            return Ok(None);
        }
        if let Some(width) = high.checked_sub(low).filter(|width| *width < LIMIT as i128) {
            if !flow.spend(width as usize + 1) {
                return Err(budget(span));
            }
            return Ok(Some(Self::Set(
                (0..=width).map(|offset| low + offset).collect(),
            )));
        }
        Ok(Some(Self::Interval(low, high)))
    }

    pub(super) fn valid(&self) -> bool {
        match self {
            Self::Set(values) => {
                !values.is_empty()
                    && values.len() <= LIMIT
                    && values.windows(2).all(|pair| pair[0] < pair[1])
            }
            Self::Interval(low, high) => {
                low <= high
                    && high
                        .checked_sub(*low)
                        .is_none_or(|width| width >= LIMIT as i128)
            }
        }
    }

    pub(super) fn weight(&self) -> usize {
        match self {
            Self::Set(values) => values.len() + 1,
            Self::Interval(..) => 3,
        }
    }

    pub(super) fn bounds(&self) -> (i128, i128) {
        match self {
            Self::Set(values) => (values[0], values[values.len() - 1]),
            Self::Interval(low, high) => (*low, *high),
        }
    }

    pub(super) fn reflect(
        &self,
        bounds: &Self,
        sum: i128,
        flow: &mut Flow,
        span: Span,
    ) -> Result<Option<Self>> {
        if !flow.spend(self.weight() + 1) {
            return Err(budget(span));
        }
        let (min, max) = bounds.bounds();
        let low = sum - max;
        let high = sum - min;
        match self {
            Self::Set(values) => {
                let result: Vec<_> = values
                    .iter()
                    .rev()
                    .copied()
                    .filter(|n| (low..=high).contains(n))
                    .map(|n| sum - n)
                    .collect();
                Ok((!result.is_empty()).then_some(Self::Set(result)))
            }
            Self::Interval(left, right) => {
                Self::interval(sum - (*right).min(high), sum - (*left).max(low), flow, span)
            }
        }
    }

    pub(in super::super) fn compare(
        &self,
        other: &Self,
        order: Ordering,
        same: bool,
        flow: &mut Flow,
        span: Span,
    ) -> Result<(bool, bool)> {
        let size = self.weight().saturating_add(other.weight());
        if !flow.spend(size.saturating_mul(2).saturating_add(4)) {
            return Err(budget(span));
        }
        if !self.valid() || !other.valid() {
            return Err(invalid(span));
        }

        if order == Ordering::Equal {
            let equal = self.overlaps(other);
            let singletons = matches!((self, other), (Self::Set(left), Self::Set(right))
                if left.len() == 1 && right.len() == 1);

            return Ok((equal, !(same || equal && singletons)));
        }
        if same {
            return Ok((false, self.overlaps(other)));
        }

        let (left, right) = if order == Ordering::Less {
            (self, other)
        } else {
            (other, self)
        };
        let (low, high) = left.bounds();
        let (other_low, other_high) = right.bounds();

        Ok((low < other_high, high >= other_low))
    }

    pub(self) fn overlaps(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Interval(a, b), Self::Interval(c, d)) => a <= d && c <= b,
            (Self::Set(values), Self::Interval(low, high))
            | (Self::Interval(low, high), Self::Set(values)) => {
                values.iter().any(|value| low <= value && value <= high)
            }
            (Self::Set(left), Self::Set(right)) => Self::sets_overlap(left, right),
        }
    }

    pub(self) fn sets_overlap(left: &[i128], right: &[i128]) -> bool {
        let (mut i, mut j) = (0, 0);
        while i < left.len() && j < right.len() {
            match left[i].cmp(&right[j]) {
                Ordering::Less => i += 1,
                Ordering::Greater => j += 1,
                Ordering::Equal => return true,
            }
        }
        false
    }

    pub(super) fn join(&self, other: &Self, flow: &mut Flow, span: Span) -> Result<Self> {
        if !flow.spend(
            self.weight()
                .saturating_add(other.weight())
                .saturating_add(1),
        ) {
            return Err(budget(span));
        }
        if !self.valid() || !other.valid() {
            return Err(invalid(span));
        }
        if let (Self::Set(left), Self::Set(right)) = (self, other) {
            let values = left.iter().chain(right).copied().collect::<Vec<_>>();
            return Ok(Self::set(&values, flow, span)?.expect("nonempty union"));
        }
        let (left, right) = self.bounds();
        let (low, high) = other.bounds();
        Ok(Self::interval(left.min(low), right.max(high), flow, span)?.expect("nonempty hull"))
    }

    pub(super) fn fits(&self, other: &Self, flow: &mut Flow, span: Span) -> Result<bool> {
        if !flow.spend(4) {
            return Err(budget(span));
        }
        match (self, other) {
            (_, Self::Interval(low, high)) => {
                let (first, last) = self.bounds();
                Ok(first >= *low && last <= *high)
            }
            (Self::Set(left), Self::Set(right)) => {
                if !flow.spend(left.len() * (right.len().checked_ilog2().unwrap_or(0) as usize + 1))
                {
                    return Err(budget(span));
                }
                Ok(left.iter().all(|value| right.binary_search(value).is_ok()))
            }
            _ => Ok(false),
        }
    }
}

#[cfg(test)]
mod tests;
