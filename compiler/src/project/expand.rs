use super::selection::Select;
use super::{git, packages::Builder};
use crate::ast::Span;
use crate::diagnostic::Diagnostic;
use crate::modules::{Failure, MAX_DEPTH, MAX_EDGES, MAX_FILES};
use std::collections::BTreeSet;

impl Builder {
    pub(super) fn expand(
        &mut self,
        owner: usize,
        policy: &impl Select,
        seen: &mut BTreeSet<usize>,
        root: Option<&str>,
    ) -> Result<(), Failure> {
        if !seen.insert(owner) {
            return Ok(());
        }
        let input = &self.packages.manifests[owner];
        if self.stack.len() >= MAX_DEPTH {
            return Err(input.failure(Diagnostic::unsupported(
                "package graph budget exhausted",
                Span::default(),
            )));
        }
        let imports = &input.imports;
        let mut edges = imports
            .locals
            .iter()
            .map(|(name, dir)| (name.clone(), dir.span))
            .chain(
                imports
                    .remotes
                    .iter()
                    .map(|(name, remote)| (name.clone(), remote.span)),
            )
            .collect::<Vec<_>>();
        edges.sort_by_key(|(name, span)| (root.is_none() && policy.last(name), span.start));
        self.stack.push(owner);
        for (name, span) in edges {
            let branch = root.unwrap_or(&name);
            let target = if let Some(id) = self.packages.edges[owner].get(&name) {
                *id
            } else {
                let id = self.attach(owner, &name, policy, branch)?;
                self.packages.edges[owner].insert(name.clone(), id);
                id
            };
            if let Some(start) = self.stack.iter().position(|&id| id == target) {
                let chain = self.stack[start..]
                    .iter()
                    .chain([&target])
                    .map(|&id| self.packages.origins[id].as_str())
                    .collect::<Vec<_>>()
                    .join(" -> ");
                return Err(self.packages.manifests[owner].failure(Diagnostic::new(
                    "E502",
                    format!("package cycle through {name:?}: {chain}"),
                    span,
                )));
            }
            self.expand(target, policy, seen, Some(branch))?;
        }
        self.stack.pop();
        Ok(())
    }

    pub(super) fn attach(
        &mut self,
        owner: usize,
        name: &str,
        policy: &impl Select,
        branch: &str,
    ) -> Result<usize, Failure> {
        let manifest = &self.packages.manifests[owner];
        let remote = &manifest.imports.remotes[name];
        let origin = &self.packages.origins[owner];
        let revision = policy
            .select(branch, origin, name, remote)
            .map_err(|err| manifest.failure(err))?;
        self.edges += 1;
        if self.edges > MAX_EDGES {
            return Err(manifest.failure(Diagnostic::unsupported(
                "package dependency edge limit",
                remote.span,
            )));
        }
        let key = revision.id();
        if let Some(id) = self.packages.origins.iter().position(|id| *id == key) {
            let existing = self.packages.manifests[id]
                .repo
                .as_ref()
                .expect("remote identity");
            revision
                .verify(&existing.package.digest, remote.span)
                .map_err(|err| manifest.failure(err))?;
            return Ok(id);
        }
        if self.packages.manifests.len() >= MAX_FILES || self.stack.len() >= MAX_DEPTH {
            return Err(manifest.failure(Diagnostic::unsupported(
                "package graph budget exhausted",
                remote.span,
            )));
        }
        let input = git::manifest(&revision, remote.span).map_err(|err| manifest.failure(err))?;
        self.visit(input)
    }
}
