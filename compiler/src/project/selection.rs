use super::Packages;
use crate::artifact::lock::{Lock, Request, validate::package_id};
use crate::ast::Span;
use crate::check::manifest::imports::Remote;
use crate::diagnostic::Diagnostic;
use crate::modules::Failure;
use std::path::{Path, PathBuf};

pub(super) fn local_id(base: &Path, root: &Path) -> Option<String> {
    let common = base.ancestors().find(|dir| root.starts_with(dir))?;
    let mut relative = PathBuf::new();
    for _ in base.strip_prefix(common).ok()?.components() {
        relative.push("..");
    }
    relative.push(root.strip_prefix(common).ok()?);
    let text = relative.to_str()?.trim_end_matches('/');
    Some(format!(
        "local:{}",
        if text.is_empty() { "." } else { text }
    ))
}

pub(super) struct Revision {
    pub(super) source: String,
    pub(super) commit: String,
    pub(super) expected: Option<String>,
}

impl Revision {
    pub(super) fn id(&self) -> String {
        package_id(&self.source, &self.commit, ".")
    }

    pub(super) fn verify(&self, digest: &str, span: Span) -> Result<(), Diagnostic> {
        if let Some(expected) = &self.expected
            && expected != digest
        {
            return Err(Diagnostic::new(
                "E504",
                format!(
                    "{} at {} expected {}, found {digest}",
                    self.source, self.commit, expected
                ),
                span,
            ));
        }
        Ok(())
    }
}

pub(super) trait Select {
    fn last(&self, _: &str) -> bool {
        false
    }

    fn select(
        &self,
        root: &str,
        origin: &str,
        name: &str,
        remote: &Remote,
    ) -> Result<Revision, Diagnostic>;
}

impl Select for Lock {
    fn select(
        &self,
        _: &str,
        origin: &str,
        name: &str,
        remote: &Remote,
    ) -> Result<Revision, Diagnostic> {
        let request = remote.required(origin, name, Some(self))?;
        let package = self
            .package(&request.package)
            .expect("validated remote package");
        Ok(Revision {
            source: package.source.clone(),
            commit: package.revision.clone(),
            expected: Some(package.digest.clone()),
        })
    }
}

impl Lock {
    pub(crate) fn request(&self, origin: &str, name: &str) -> Option<&Request> {
        self.requests
            .binary_search_by(|entry| {
                (entry.from.as_str(), entry.alias.as_str()).cmp(&(origin, name))
            })
            .ok()
            .map(|index| &self.requests[index])
    }
}

impl Remote {
    pub(crate) fn matches(&self, request: &Request) -> bool {
        self.fetch == request.fetch
            && self.kind == request.selector.kind
            && self.selector == request.selector.value
    }

    pub(crate) fn required<'a>(
        &self,
        origin: &str,
        name: &str,
        lock: Option<&'a Lock>,
    ) -> Result<&'a Request, Diagnostic> {
        let expected = || {
            format!(
                "{origin} import {name} from {} ({} {})",
                self.fetch, self.kind, self.selector
            )
        };
        let request = lock
            .and_then(|lock| lock.request(origin, name))
            .ok_or_else(|| {
                Diagnostic::new(
                    "E503",
                    format!("missing root mod.lock selection for {}", expected()),
                    self.span,
                )
            })?;
        if !self.matches(request) {
            return Err(Diagnostic::new(
                "E503",
                format!(
                    "{} conflicts with root mod.lock selection {} ({} {}) for {}",
                    expected(),
                    request.fetch,
                    request.selector.kind,
                    request.selector.value,
                    request.package
                ),
                self.span,
            ));
        }
        Ok(request)
    }
}

impl Packages {
    pub(super) fn verify_local(&self, lock: Option<&Lock>) -> Result<(), Failure> {
        for (owner, input) in self.manifests.iter().enumerate() {
            for (name, remote) in &input.imports.remotes {
                remote
                    .required(&self.origins[owner], name, lock)
                    .map_err(|error| input.failure(error))?;
            }
        }
        if let Some(lock) = lock {
            for (index, request) in lock.requests.iter().enumerate() {
                if request.from.starts_with("local:") && !self.origins.contains(&request.from) {
                    return Err(Failure {
                        path: self.root_manifest().root().join("mod.lock"),
                        source: String::new(),
                        errors: vec![Diagnostic::new(
                            "E503",
                            format!(
                                "requests[{index}].from {} is not a package in the local graph",
                                request.from
                            ),
                            Span::default(),
                        )],
                    });
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::driver::Scratch;
    use crate::project::Manifest;
    use std::fs;

    pub(super) const EXAMPLE: &str = include_str!("../../../docs/schemas/examples/mod.lock");

    #[test]
    pub(super) fn local_names_are_relative_to_the_root_even_for_external_packages() {
        let base = Path::new("/workspace/team/app");
        for (path, expected) in [
            ("/workspace/team/app", "local:."),
            ("/workspace/team/app/geometry", "local:geometry"),
            ("/workspace/team/shared/lib", "local:../shared/lib"),
            ("/workspace", "local:../.."),
            ("/elsewhere", "local:../../../elsewhere"),
        ] {
            assert_eq!(local_id(base, Path::new(path)).as_deref(), Some(expected));
        }
    }

    #[test]
    pub(super) fn matches_normalized_local_selection_and_preserves_the_actual_selector() {
        let dir = Scratch::new(&std::env::temp_dir()).unwrap();
        let path = dir.path.join("mod.mwy");
        let root = r#"->import:{->geometry:{->fetch:"https://example.com:443/geometry.git";->ref:"main"}}"#;
        fs::write(&path, root).unwrap();
        let manifest = Manifest::load(path).unwrap();
        let remote = &manifest.imports.remotes["geometry"];
        let mut lock = Lock::parse(EXAMPLE.as_bytes()).unwrap();
        let error = remote
            .required("local:.", "geometry", Some(&lock))
            .unwrap_err();
        assert_eq!(error.code, "E503");
        assert!(error.message.contains("refs/heads/main") && error.message.contains("hash"));
        lock.requests[0].selector.kind = "ref".into();
        lock.requests[0].selector.value = "refs/heads/main".into();
        assert!(remote.required("local:.", "geometry", Some(&lock)).is_ok());
        assert!(
            remote
                .required("local:lib", "geometry", Some(&lock))
                .is_err()
        );
        assert!(remote.required("local:.", "other", Some(&lock)).is_err());
    }
}
