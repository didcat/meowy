use super::*;
use domain::Values;
use observations::Logical;

pub(super) struct LogicalHistory<'a> {
    pub(self) row: &'a Row,
    pub(self) guard: &'a guards::Fact,
    pub(self) left: Option<(u8, bool)>,
    pub(self) right: Option<(u8, bool)>,
}

pub(in super::super) struct LogicalPaths<'a> {
    pub(in super::super) bypass: Option<usize>,
    pub(in super::super) right: Option<(usize, &'a Scalar)>,
}

impl Snapshots {
    pub(super) fn logical_expression(
        &mut self,
        point: PointId,
        logical: &Logical,
        flow: &mut Flow,
        span: Span,
    ) -> Result<()> {
        let LogicalHistory {
            row,
            guard,
            left,
            right,
        } = self.logical_history(point, logical, flow, span)?;
        let control = guard.input.control == Some(true)
            || left.is_some_and(|(_, control)| control)
            || right.is_some_and(|(_, control)| control);
        let values = match row.before {
            Value::Missing => None,
            Value::Known(id) => {
                let state = self.states.get(id).ok_or_else(|| invalid(span))?;
                if state.owner() != row.owner {
                    return Err(invalid(span));
                }
                if state.reach == FALSE {
                    Some(0)
                } else if guard.input.control.is_none() {
                    None
                } else {
                    left.and_then(|(values, _)| {
                        let bypass = 1 << u8::from(logical.or);
                        let skipped = values & bypass;
                        if values & (3 ^ bypass) == 0 {
                            Some(skipped)
                        } else {
                            right.map(|(values, _)| skipped | values)
                        }
                    })
                }
            }
        };
        self.record_expression(
            point,
            Fact {
                owner: row.owner,
                value: values.map(|values| Scalar {
                    domain: Domain {
                        values: (values != 0).then_some(Values::Bool(values)),
                        null: false,
                    },
                    local: None,
                    version: None,
                    origin: (values != 0).then_some(Origin::Expression(row.owner, point)),
                    control,
                }),
            },
            flow,
            span,
        )
    }

    pub(self) fn logical_history(
        &self,
        point: PointId,
        logical: &Logical,
        flow: &mut Flow,
        span: Span,
    ) -> Result<LogicalHistory<'_>> {
        if !flow.spend(10) {
            return Err(budget(span));
        }
        let guard = self
            .guards
            .get(&logical.condition)
            .ok_or_else(|| invalid(span))?;
        let input = guard.input;
        let row = self
            .rows
            .get(&Port::Normal(point))
            .ok_or_else(|| invalid(span))?;
        if input.point != point
            || input.source.owner != row.owner
            || !input.source.normal
            || input.source.control && input.control != Some(true)
            || row.before != row.after
            || [point, logical.condition, input.source.input].contains(&logical.right)
        {
            return Err(invalid(span));
        }
        let left =
            self.logical_operand(input.source.input, logical.condition, row.owner, flow, span)?;
        let right = self.logical_operand(
            logical.right,
            input.arms[usize::from(logical.or)],
            row.owner,
            flow,
            span,
        )?;
        Ok(LogicalHistory {
            row,
            guard,
            left,
            right,
        })
    }

    pub(in super::super) fn logical_selected(
        &self,
        point: PointId,
        logical: &Logical,
        before: usize,
        flow: &mut Flow,
        span: Span,
    ) -> Result<Option<(usize, &Scalar)>> {
        let Some(paths) = self.logical_paths(point, logical, before, !logical.or, flow, span)?
        else {
            return Ok(None);
        };
        if paths.bypass.is_some() {
            return Err(invalid(span));
        }
        Ok(paths.right)
    }

    pub(in super::super) fn logical_paths(
        &self,
        point: PointId,
        logical: &Logical,
        before: usize,
        taken: bool,
        flow: &mut Flow,
        span: Span,
    ) -> Result<Option<LogicalPaths<'_>>> {
        let LogicalHistory {
            row,
            guard,
            left,
            right,
        } = self.logical_history(point, logical, flow, span)?;
        if row.after != Value::Known(before) || logical.right <= point {
            return Err(invalid(span));
        }

        let Some((left, false)) = left else {
            return Ok(None);
        };
        if row.control != Some(false)
            || guard.input.control != Some(false)
            || guard.authority != guards::Authority::Boolean(left)
        {
            return Ok(None);
        }

        let bit = 1 << u8::from(taken);
        let eval = 1 << u8::from(!logical.or);
        let right = if left & eval != 0 {
            let Some((values, false)) = right else {
                return Ok(None);
            };
            if values & bit != 0 {
                let arm = guard.input.arms[usize::from(logical.or)];
                let region = &self.rows[&Port::Normal(arm)];
                let source = &self.rows[&Port::Normal(logical.right)];
                if region.control != Some(false) || source.control != Some(false) {
                    return Ok(None);
                }
                let Value::Known(id) = source.after else {
                    return Err(invalid(span));
                };
                let value = self.expressions[&logical.right]
                    .value
                    .as_ref()
                    .ok_or_else(|| invalid(span))?;
                Some((id, value))
            } else {
                None
            }
        } else {
            None
        };
        let mut bypass = None;
        if taken == logical.or && left & bit != 0 {
            if !flow.spend(7) {
                return Err(budget(span));
            }
            let arm = guard.input.arms[usize::from(!logical.or)];
            if !self.rows.contains_key(&Port::Normal(arm)) {
                return Ok(None);
            }
            let history =
                self.expression_history(row.owner, Port::Entry(arm), Port::Normal(arm), span)?;
            let Value::Known(id) = history.after else {
                return Ok(None);
            };
            let state = self.states.get(id).ok_or_else(|| invalid(span))?;
            if state.owner() != row.owner {
                return Err(invalid(span));
            }
            if state.reach != FALSE {
                if history.control != Some(false) {
                    return Ok(None);
                }
                bypass = Some(id);
            }
        }
        Ok(Some(LogicalPaths { bypass, right }))
    }

    pub(self) fn logical_operand(
        &self,
        point: PointId,
        region: PointId,
        owner: usize,
        flow: &mut Flow,
        span: Span,
    ) -> Result<Option<(u8, bool)>> {
        if !flow.spend(8) {
            return Err(budget(span));
        }
        let row = self.rows.get(&Port::Normal(region));
        let source = self.rows.get(&Port::Normal(point));
        let fact = self.expressions.get(&point);
        if row.is_some_and(|row| row.owner != owner || row.before != row.after)
            || source.is_some_and(|source| source.owner != owner || source.before != source.after)
            || fact.is_some_and(|fact| fact.owner != owner || source.is_none())
            || row.is_some_and(|row| {
                source.map_or(row.after != Value::Missing, |source| {
                    row.after != source.after
                })
            })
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
        let value = fact.and_then(|fact| fact.value.as_ref());
        let values = match value.map(|value| &value.domain) {
            Some(domain) if *domain == Domain::BOTTOM => Some(0),
            Some(Domain {
                values: Some(Values::Bool(values)),
                null: false,
            }) if (1..=3).contains(values) => Some(*values),
            None => None,
            _ => return Err(invalid(span)),
        };
        let values = if state.reach == FALSE {
            Some(0)
        } else {
            values
        };
        Ok(values.map(|values| (values, value.is_some_and(|value| value.control))))
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod boundaries;
