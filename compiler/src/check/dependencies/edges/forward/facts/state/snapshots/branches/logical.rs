use super::*;
use guards::{Refinement, Selected};

impl Snapshots {
    pub(super) fn selected_branch(
        &self,
        selected: &Selected,
        before: usize,
        owner: usize,
        taken: bool,
        flow: &mut Flow,
        span: Span,
    ) -> Result<(usize, Option<State>)> {
        if !flow.spend(3) {
            return Err(budget(span));
        }
        let Some(id) = selected.state else {
            if selected.refinement.is_some() || !selected.bypasses.is_empty() {
                return Err(invalid(span));
            }
            let after = self.states[before].restrict(FALSE, flow, span, self.room())?;
            return Ok((before, Some(after)));
        };
        let base = self.live_branch_state(id, owner, span)?;
        let mut after = match selected.refinement {
            Some(Refinement::Boolean(read)) => {
                self.refine_state(read, None, id, taken, flow, span)?
            }
            Some(Refinement::Integer(test)) => self.integer_state(test, id, taken, flow, span)?,
            None => None,
        };
        let mut used = after.as_ref().map_or(0, State::allocation);
        for &bypass in selected.bypasses.iter().rev() {
            if !flow.spend(3) {
                return Err(budget(span));
            }
            let skipped = self.live_branch_state(bypass, owner, span)?;
            if bypass == id && after.is_none() {
                continue;
            }
            let room = self.room().checked_sub(used).ok_or_else(|| budget(span))?;
            let right = after.as_ref().unwrap_or(base);
            let joined = skipped.join(right, flow, span, room)?;
            used += joined.allocation();
            after = Some(joined);
        }
        if let Some(after) = &mut after {
            after.used = used;
        }
        Ok((id, after))
    }

    pub(self) fn live_branch_state(&self, id: usize, owner: usize, span: Span) -> Result<&State> {
        self.states
            .get(id)
            .filter(|state| state.owner() == owner && state.reach != FALSE)
            .ok_or_else(|| invalid(span))
    }
}
