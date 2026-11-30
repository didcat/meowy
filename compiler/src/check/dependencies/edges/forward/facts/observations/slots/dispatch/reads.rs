use super::*;

impl Checker {
    pub(super) fn scalar_dispatch_reads<'a>(
        &mut self,
        reports: &'a Reports,
        graph: &graph::Graph<'_>,
        observations: &mut Observations<'a, '_>,
        span: Span,
        parts: &mut usize,
    ) -> Result<()> {
        if reports.effects.len() > MAX_EDGES || !self.flow.spend(reports.effects.len() + 1) {
            return Err(budget(span));
        }
        for (&point, source) in &reports.effects {
            let (owner, Effect::Read { local, control, .. }) = source else {
                continue;
            };
            if !self
                .flow
                .spend(reports.receivers.len().checked_ilog2().unwrap_or(0) as usize + 3)
            {
                return Err(budget(span));
            }
            let Some(&(_, dispatch, _)) = reports.receivers.get(local) else {
                continue;
            };
            let init = Port::Operation(dispatch);
            let Some(source_at_init) = observations.sources.get(&init).copied() else {
                continue;
            };
            let (init_owner, Effect::Dispatch(op)) = source_at_init else {
                return Err(invalid(span));
            };
            if init_owner != owner || op.local != *local {
                return Err(invalid(span));
            }
            match observations.dispatch_input(dispatch, source_at_init, span)? {
                Receiver::Record(expected) => {
                    let Some(record) =
                        self.read_record_receiver(reports, point, *local, *owner, span)?
                    else {
                        continue;
                    };
                    if record != expected {
                        return Err(invalid(span));
                    }
                }
                Receiver::Scalar(expected) => {
                    let Some(source) =
                        self.read_scalar_receiver_input(reports, point, *owner, span)?
                    else {
                        continue;
                    };
                    if source != (op.input, expected) {
                        return Err(invalid(span));
                    }
                }
            }
            let read = Port::Operation(point);
            let result = Port::Normal(point);
            let edges = [
                Edge::new(Port::Entry(point), read, Route::Next),
                Edge::new(read, result, Route::Next),
            ];
            for edge in edges {
                self.scalar_scope_edges(graph, *owner, edge.to, Family::LocalRead, &[edge], span)?;
            }
            if !graph.nodes.contains_key(&read) {
                continue;
            }
            let normal = graph.nodes.contains_key(&result);
            *parts = parts
                .checked_sub(1 + usize::from(normal))
                .ok_or_else(|| budget(span))?;
            if observations.sources.insert(read, source).is_some() {
                return Err(invalid(span));
            }
            if normal {
                let forward = Forward {
                    owner: *owner,
                    input: init,
                    control: *control,
                };
                if observations.sources.contains_key(&result)
                    || observations.logical.contains_key(&result)
                    || observations.forwarded.insert(result, forward).is_some()
                {
                    return Err(invalid(span));
                }
            }
        }
        Ok(())
    }
}
