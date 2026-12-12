use super::Manifest;
use crate::ast::Span;
use crate::diagnostic::Diagnostic;
use crate::modules::{Failure, MAX_BYTES, MAX_DEPTH, MAX_EDGES, MAX_FILES};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

#[derive(Default)]
pub(crate) struct Packages {
    pub(crate) manifests: Vec<Manifest>,
    pub(crate) edges: Vec<BTreeMap<String, usize>>,
    pub(crate) origins: Vec<String>,
    pub(crate) lock: Option<crate::artifact::lock::Loaded>,
}

#[derive(Default)]
pub(super) struct Builder {
    pub(super) packages: Packages,
    pub(super) ids: BTreeMap<PathBuf, usize>,
    pub(super) stack: Vec<usize>,
    pub(super) bytes: usize,
    pub(super) edges: usize,
}

impl Packages {
    pub(crate) fn load(root: Manifest) -> Result<Self, Failure> {
        let path = root.root().join("mod.lock");
        let lock = crate::artifact::lock::Lock::load(&path)?;
        let mut packages = Self::local(root)?;
        packages.verify_local(lock.as_ref().map(|file| &file.lock))?;
        if let Some(file) = lock {
            let unavailable = |message| Failure {
                path: path.clone(),
                source: String::new(),
                errors: vec![Diagnostic::new("E507", message, Span::default())],
            };
            let current = crate::artifact::distribution::current().map_err(unavailable)?;
            let expected = &file.lock.distribution;
            if expected != &current {
                return Err(unavailable(format!(
                    "locked distribution {} {} differs from the running distribution {} {}",
                    expected.version, expected.digest, current.version, current.digest
                )));
            }
            for (id, input) in packages.manifests.iter().enumerate() {
                for (name, remote) in &input.imports.remotes {
                    let request = file
                        .lock
                        .request(&packages.origins[id], name)
                        .expect("validated local request");
                    let package = file
                        .lock
                        .packages
                        .binary_search_by(|p| p.id.cmp(&request.package))
                        .expect("validated remote package");
                    super::git::check(&file.lock.packages[package], remote.span)
                        .map_err(|error| input.failure(error))?;
                }
            }
            packages.lock = Some(file);
        }
        Ok(packages)
    }

    pub(super) fn local(root: Manifest) -> Result<Self, Failure> {
        let mut builder = Builder::default();
        builder.visit(root)?;
        Ok(builder.packages)
    }

    pub(crate) fn root_manifest(&self) -> &Manifest {
        &self.manifests[0]
    }
}

impl Builder {
    pub(super) fn visit(&mut self, input: Manifest) -> Result<usize, Failure> {
        self.bytes += input.source.len();
        if self.bytes > MAX_BYTES {
            return Err(input.failure(Diagnostic::unsupported(
                "package manifest byte limit",
                Span::default(),
            )));
        }
        let base = self.packages.manifests.first().unwrap_or(&input).root();
        let origin = super::selection::local_id(base, input.root()).ok_or_else(|| {
            input.failure(Diagnostic::unsupported(
                "local package ID outside UTF-8",
                Span::default(),
            ))
        })?;
        self.packages.origins.push(origin);

        let id = self.packages.manifests.len();
        let mut locals = input
            .imports
            .locals
            .iter()
            .map(|(name, dir)| (name.clone(), dir.span))
            .collect::<Vec<_>>();
        locals.sort_by_key(|(_, span)| span.start);
        self.ids.insert(input.path.clone(), id);
        self.packages.manifests.push(input);
        self.packages.edges.push(BTreeMap::new());
        self.stack.push(id);
        for (name, span) in locals {
            let target = self.dependency(id, &name, span)?;
            self.packages.edges[id].insert(name, target);
        }
        self.stack.pop();
        Ok(id)
    }

    pub(super) fn dependency(
        &mut self,
        id: usize,
        name: &str,
        span: Span,
    ) -> Result<usize, Failure> {
        let owner = &self.packages.manifests[id];
        self.edges += 1;
        if self.edges > MAX_EDGES {
            return Err(owner.failure(Diagnostic::unsupported(
                "package dependency edge limit",
                span,
            )));
        }
        let dir = &owner.imports.locals[name].path;
        let missing = |reason: &str| {
            owner.failure(Diagnostic::new(
                "E501",
                format!("cannot resolve import.{name}.path {dir:?}: {reason}"),
                span,
            ))
        };
        let root =
            fs::canonicalize(owner.root().join(dir)).map_err(|err| missing(&err.to_string()))?;
        let path = root.join("mod.mwy");
        if !path.is_file() {
            return Err(missing("expected a package directory with mod.mwy"));
        }
        if let Some(target) = self.ids.get(&path).copied() {
            if let Some(index) = self.stack.iter().position(|item| *item == target) {
                let mut chain = self.stack[index..]
                    .iter()
                    .map(|&item| self.packages.manifests[item].path.display().to_string())
                    .collect::<Vec<_>>();
                chain.push(path.display().to_string());
                return Err(owner.failure(Diagnostic::new(
                    "E502",
                    format!("package cycle through {name:?}: {}", chain.join(" -> ")),
                    span,
                )));
            }
            return Ok(target);
        }
        if self.packages.manifests.len() >= MAX_FILES || self.stack.len() >= MAX_DEPTH {
            return Err(owner.failure(Diagnostic::unsupported(
                "package graph budget exhausted",
                span,
            )));
        }
        self.visit(Manifest::load(path)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::driver::Scratch;
    use std::path::Path;

    pub(super) fn write(root: &Path, name: &str, body: &str) {
        fs::create_dir_all(root.join(name)).unwrap();
        fs::write(root.join(name).join("mod.mwy"), body).unwrap();
    }

    pub(super) fn load(root: &Path) -> Result<Packages, Failure> {
        Packages::load(Manifest::load(root.join("mod.mwy"))?)
    }

    #[test]
    pub(super) fn canonical_diamonds_share_one_manifest_and_ignore_dependency_locks() {
        let tmp = Scratch::new(&std::env::temp_dir()).unwrap();
        let root = &tmp.path;
        write(root, ".", r#"->import:{->a:{->path:"a"};->b:{->path:"b"}}"#);
        write(root, "a", r#"->import:{->left:{->path:"../shared"}}"#);
        write(root, "b", r#"->import:{->right:{->path:"../a/../shared"}}"#);
        write(root, "shared", r#"->export:{->n:7}"#);
        fs::write(root.join("shared/mod.lock"), "ignored").unwrap();
        let graph = load(root).unwrap();
        assert_eq!(graph.manifests.len(), 4);
        let a = graph.edges[0]["a"];
        let b = graph.edges[0]["b"];
        assert_ne!(a, b);
        assert_eq!(graph.edges[a]["left"], graph.edges[b]["right"]);
    }

    #[test]
    pub(super) fn rejects_missing_packages_cycles_and_unlocked_transitive_remotes() {
        let tmp = Scratch::new(&std::env::temp_dir()).unwrap();
        let root = &tmp.path;
        write(root, ".", r#"->import:{->dep:{->path:"child"}}"#);
        assert_eq!(load(root).err().unwrap().errors[0].code, "E501");
        fs::create_dir(root.join("child")).unwrap();
        assert_eq!(load(root).err().unwrap().errors[0].code, "E501");
        write(root, "child", r#"->import:{->again:{->path:".."}}"#);
        let failure = load(root).err().unwrap();
        assert!(failure.path.ends_with("child/mod.mwy"));
        assert_eq!(failure.errors[0].code, "E502");
        assert!(failure.errors[0].message.contains("again"));

        write(
            root,
            "child",
            r#"->import:{->remote:{->fetch:"https://example.com/lib.git";->tag:"v1"}}"#,
        );
        fs::write(root.join("child/mod.lock"), "ignored").unwrap();
        let failure = load(root).err().unwrap();
        assert_eq!(failure.errors[0].code, "E503");
        assert!(failure.path.ends_with("child/mod.mwy"));
    }

    #[test]
    pub(super) fn package_depth_is_bounded_before_recursion() {
        let tmp = Scratch::new(&std::env::temp_dir()).unwrap();
        let root = &tmp.path;
        write(root, ".", r#"->import:{->next:{->path:"1"}}"#);
        for i in 1..MAX_DEPTH {
            write(
                root,
                &i.to_string(),
                &format!("->import:{{->next:{{->path:\"../{}\"}}}}", i + 1),
            );
        }
        write(root, &MAX_DEPTH.to_string(), "");
        let failure = load(root).err().unwrap();
        assert_eq!(failure.errors[0].code, "B001");
        assert!(failure.errors[0].message.contains("package graph budget"));
    }
}
