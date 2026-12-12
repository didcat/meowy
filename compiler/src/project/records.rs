use super::Packages;
use crate::artifact::lock::{Distribution, Lock, Package, Request, Selector};
use crate::ast::Span;
use crate::diagnostic::Diagnostic;
use crate::modules::Failure;
use std::collections::BTreeMap;

impl Lock {
    pub(crate) fn package(&self, id: &str) -> Option<&Package> {
        self.packages
            .binary_search_by(|entry| entry.id.as_str().cmp(id))
            .ok()
            .map(|index| &self.packages[index])
    }
}

impl Packages {
    pub(super) fn records(&self, distribution: Distribution) -> Result<Lock, Failure> {
        let mut packages = BTreeMap::new();
        let mut requests = Vec::new();
        for (id, manifest) in self.manifests.iter().enumerate() {
            if manifest.imports.remotes.is_empty() {
                continue;
            }
            if let Some(entry) = manifest.remote_package() {
                packages.insert(entry.id.clone(), entry);
            }
            for (name, remote) in &manifest.imports.remotes {
                let target = self.edges[id]
                    .get(name)
                    .and_then(|index| self.manifests[*index].remote_package())
                    .ok_or_else(|| {
                        manifest.failure(Diagnostic::new(
                            "E503",
                            format!("no verified selection for {name}"),
                            remote.span,
                        ))
                    })?;
                requests.push(Request {
                    from: self.origins[id].clone(),
                    alias: name.clone(),
                    fetch: remote.fetch.clone(),
                    selector: Selector {
                        kind: remote.kind.clone(),
                        value: remote.selector.clone(),
                    },
                    package: target.id.clone(),
                });
                packages.insert(target.id.clone(), target);
            }
        }
        requests.sort_by(|a, b| (&a.from, &a.alias).cmp(&(&b.from, &b.alias)));
        let result = Lock {
            schema: "meowy.lock".into(),
            version: 1,
            distribution,
            requests,
            packages: packages.into_values().collect(),
        };
        result.validate().map_err(|err| {
            self.root_manifest().failure(Diagnostic::new(
                "E503",
                format!("invalid selected lock records: {err}"),
                Span::default(),
            ))
        })?;
        Ok(result)
    }

    pub(super) fn verify_records(&self, lock: &Lock) -> Result<(), Failure> {
        let selected = self.records(lock.distribution.clone())?;
        let conflict = |name: &str| Failure {
            path: self.root_manifest().root().join("mod.lock"),
            source: String::new(),
            errors: vec![Diagnostic::new(
                "E503",
                format!("lock differs from the selected graph at {name}"),
                Span::default(),
            )],
        };
        for entry in &selected.packages {
            if lock.package(&entry.id) != Some(entry) {
                return Err(conflict(&entry.id));
            }
        }
        for request in &selected.requests {
            if lock.request(&request.from, &request.alias) != Some(request) {
                return Err(conflict(&request.alias));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::driver::Scratch;
    use crate::project::{Manifest, packages::Builder, remote::Repository};
    use std::{fs, rc::Rc};

    #[test]
    pub(super) fn derives_only_reachable_records_in_stable_key_order() {
        let original =
            Lock::parse(include_bytes!("../../../docs/schemas/examples/mod.lock")).unwrap();
        let selected = &original.packages[0];
        let dir = Scratch::new(&std::env::temp_dir()).unwrap();
        let root = dir.path.join("mod.mwy");
        let requirements = format!(
            "->fetch:\"{}\";->hash:\"{}\"",
            selected.source, selected.revision
        );
        fs::write(
            &root,
            format!("->import:{{->z:{{{requirements}}};->a:{{{requirements}}}}}"),
        )
        .unwrap();
        let mut builder = Builder::default();
        builder.visit(Manifest::load(root).unwrap()).unwrap();
        let repo = Rc::new(Repository {
            root: Scratch::new(&std::env::temp_dir()).unwrap(),
            package: selected.clone(),
        });
        let path = repo.root.path.join("mod.mwy");
        fs::write(&path, "->export:{}").unwrap();
        let id = builder
            .visit(Manifest::remote(path, repo).unwrap())
            .unwrap();
        for name in ["z", "a"] {
            builder.packages.edges[0].insert(name.into(), id);
        }
        let mut lock = builder
            .packages
            .records(original.distribution.clone())
            .unwrap();
        assert_eq!(lock.packages, original.packages);
        assert_eq!(
            lock.requests
                .iter()
                .map(|r| r.alias.as_str())
                .collect::<Vec<_>>(),
            ["a", "z"]
        );
        lock.requests.insert(1, original.requests[0].clone());
        builder.packages.verify_records(&lock).unwrap();
        lock.requests.remove(0);
        let failure = builder.packages.verify_records(&lock).unwrap_err();
        assert_eq!(failure.errors[0].code, "E503");
        assert!(failure.path.ends_with("mod.lock"));
    }
}
