use super::*;
use crate::check::dependencies::grouped::MAX_GROUPS;

mod conversions;
mod negation;
mod primaries;
pub(in super::super) use primaries::Primary;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) struct Forward {
    pub(in super::super) owner: usize,
    pub(in super::super) input: Port,
    pub(in super::super) control: bool,
}

impl Checker {
    pub(super) fn scalar_wrapper_observations<'a, 'd>(
        &mut self,
        reports: &'a Reports,
        graph: &graph::Graph<'_>,
        mut observations: Observations<'a, 'd>,
        span: Span,
        parts: usize,
    ) -> Result<(Observations<'a, 'd>, usize)> {
        let len = self.group_inputs.len();
        if len > MAX_GROUPS || !self.flow.spend(len + 1) {
            return Err(budget(span));
        }
        let mut parts = parts
            .min(MAX_EDGES)
            .checked_sub(len)
            .ok_or_else(|| budget(span))?;
        let groups = self
            .group_inputs
            .iter()
            .map(|(&point, &group)| (point, group))
            .collect::<Vec<_>>();
        for (point, group) in groups {
            if !self
                .flow
                .spend(reports.effects.len().checked_ilog2().unwrap_or(0) as usize + 3)
            {
                return Err(budget(span));
            }
            let port = Port::Normal(point);
            if graph.nodes.contains_key(&Port::Operation(point)) {
                return Err(invalid(span));
            }
            if !graph.nodes.contains_key(&port) {
                continue;
            }
            if reports.effects.contains_key(&point) {
                return Err(invalid(span));
            }
            let input = self.qualified_group_input(point, group.owner, group, span)?;
            self.insert_scalar_forward(
                graph,
                &mut observations,
                (Family::Region, port),
                Forward {
                    owner: group.owner,
                    input: Port::Normal(input),
                    control: false,
                },
                span,
                &mut parts,
            )?;
        }
        if reports.effects.len() > MAX_EDGES || !self.flow.spend(reports.effects.len() + 1) {
            return Err(budget(span));
        }
        for (&point, source) in &reports.effects {
            let (owner, effect) = source;
            let (family, input, control) = match effect {
                Effect::Coercion(op) => {
                    if op.scalar.is_some() {
                        self.scalar_conversion_observation(
                            reports,
                            graph,
                            (point, source),
                            &mut observations,
                            span,
                            &mut parts,
                        )?;
                        continue;
                    }
                    if op.primary {
                        self.scalar_primary_observation(
                            reports,
                            graph,
                            (point, source),
                            &mut observations,
                            span,
                            &mut parts,
                        )?;
                        continue;
                    }
                    let input = self.forward_coercion_input(reports, point, *owner, span)?;
                    if op.op == crate::check::dependencies::CoercionKind::Forward && !op.primary {
                        if !self.flow.spend(2) {
                            return Err(budget(span));
                        }
                        if op.result != graph.nodes.contains_key(&Port::Normal(point))
                            || graph.nodes.contains_key(&Port::Operation(point))
                        {
                            return Err(invalid(span));
                        }
                    }
                    (Family::Coercion, input, op.control)
                }
                Effect::Unary(_) | Effect::Binary(_) => {
                    self.scalar_primary_observation(
                        reports,
                        graph,
                        (point, source),
                        &mut observations,
                        span,
                        &mut parts,
                    )?;
                    match effect {
                        Effect::Unary(op) if op.negation_operand(point).is_some() => {
                            self.scalar_negation_observation(
                                graph,
                                (point, source),
                                &mut observations,
                                span,
                                &mut parts,
                            )?;
                        }
                        Effect::Binary(op)
                            if op.direct_scalar_comparison()
                                || op.integer_bitwise().is_some()
                                || op.direct_integer_addition().is_some() =>
                        {
                            self.scalar_binary_observation(
                                graph,
                                (point, source),
                                &mut observations,
                                span,
                                &mut parts,
                            )?;
                        }
                        _ => {}
                    }
                    continue;
                }
                Effect::Narrowing(op) => {
                    let input = self.unchanged_narrowing_input(reports, point, *owner, span)?;
                    if !op.changed {
                        if !self.flow.spend(2) {
                            return Err(budget(span));
                        }
                        if op.result != graph.nodes.contains_key(&Port::Normal(point))
                            || graph.nodes.contains_key(&Port::Operation(point))
                        {
                            return Err(invalid(span));
                        }
                    }
                    (Family::Narrowing, input, op.control)
                }
                Effect::Typed(op) => {
                    let input = self.unchanged_ascription_input(reports, point, *owner, span)?;
                    if op.op != crate::check::dependencies::TypedKind::Ascription
                        || op.changed
                        || !op.normal
                    {
                        continue;
                    }
                    if !self.flow.spend(2) {
                        return Err(budget(span));
                    }
                    if op.operation != graph.nodes.contains_key(&Port::Operation(point))
                        || op.result != graph.nodes.contains_key(&Port::Normal(point))
                    {
                        return Err(invalid(span));
                    }
                    if op.operation {
                        self.typed_effect_stage(reports, *owner, Port::Operation(point), span)?
                            .ok_or_else(|| invalid(span))?;
                        self.insert_scalar_forward(
                            graph,
                            &mut observations,
                            (Family::Typed, Port::Operation(point)),
                            Forward {
                                owner: *owner,
                                input: Port::Normal(op.input),
                                control: op.control,
                            },
                            span,
                            &mut parts,
                        )?;
                    }
                    (Family::Typed, input, op.control)
                }
                _ => continue,
            };
            if let Some(input) = input {
                self.insert_scalar_forward(
                    graph,
                    &mut observations,
                    (family, Port::Normal(point)),
                    Forward {
                        owner: *owner,
                        input: Port::Normal(input),
                        control,
                    },
                    span,
                    &mut parts,
                )?;
            }
        }
        Ok((observations, parts))
    }

    pub(self) fn insert_scalar_forward(
        &mut self,
        graph: &graph::Graph<'_>,
        observations: &mut Observations<'_, '_>,
        stage: (Family, Port),
        forward: Forward,
        span: Span,
        parts: &mut usize,
    ) -> Result<()> {
        if !self.flow.spend(7) {
            return Err(budget(span));
        }
        let from = match stage {
            (Family::Typed, Port::Normal(point)) => Port::Operation(point),
            _ => forward.input,
        };
        let edge = (stage.0, Edge::new(from, stage.1, Route::Next));
        let node = graph.nodes.get(&stage.1).ok_or_else(|| invalid(span))?;
        let [input] = node.incoming.as_slice() else {
            return Err(invalid(span));
        };
        let source = graph
            .nodes
            .get(&from)
            .map(|node| node.site)
            .or_else(|| graph.external.get(&from).copied());
        if node.site != self.scalar_port_site(stage.1, forward.owner, span)?
            || input.source != self.scalar_port_site(from, forward.owner, span)?
            || input.source.block != node.site.block
            || source != Some(input.source)
            || input.reached != graph.nodes.contains_key(&from)
            || graph.edges.get(input.edge) != Some(&edge)
        {
            return Err(invalid(span));
        }
        *parts = parts.checked_sub(1).ok_or_else(|| budget(span))?;
        if observations.forwarded.insert(stage.1, forward).is_some() {
            return Err(invalid(span));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod coercions;

#[cfg(test)]
mod narrowing;

#[cfg(test)]
mod ascriptions;
