use super::Manifest;
use crate::artifact::lock::Package;
use crate::artifact::lock::validate::package_id;
use crate::check::Result;
use crate::check::manifest::invalid;
use crate::driver::Scratch;
use crate::modules::{self, Failure};
use std::path::{Path, PathBuf};
use std::rc::Rc;

pub(super) struct Repository {
    pub(super) root: Scratch,
    pub(super) package: Package,
}

impl Manifest {
    pub(super) fn remote(
        path: PathBuf,
        repo: Rc<Repository>,
    ) -> std::result::Result<Self, Failure> {
        let inside = path.strip_prefix(&repo.root.path).is_ok_and(|rest| {
            rest.components()
                .all(|part| matches!(part, std::path::Component::Normal(_)))
        });
        if !inside {
            return Err(Failure {
                path,
                source: String::new(),
                errors: vec![invalid(
                    "package escapes its repository",
                    crate::ast::Span::default(),
                )],
            });
        }
        let mut input = Self::load(path).map_err(|mut failure| {
            if let Ok(member) = failure.path.strip_prefix(&repo.root.path) {
                failure.path = PathBuf::from(&repo.package.id).join(member);
            }
            failure
        })?;
        input.repo = Some(repo);
        input.check_paths().map_err(|error| input.failure(error))?;
        Ok(input)
    }

    pub(crate) fn label(&self, path: &Path) -> PathBuf {
        if let Some(repo) = &self.repo {
            if let Ok(member) = path.strip_prefix(self.root())
                && let Some(package) = self.remote_package()
            {
                return PathBuf::from(package.id).join(member);
            }
            if let Ok(member) = path.strip_prefix(&repo.root.path) {
                return PathBuf::from(&repo.package.id).join(member);
            }
        }
        path.to_owned()
    }

    pub(crate) fn boundary(&self) -> Option<&Path> {
        self.repo.as_ref().map(|repo| repo.root.path.as_path())
    }

    pub(super) fn check_paths(&self) -> Result<()> {
        let check = |path: &str, span| -> Result<()> {
            modules::normalize(self.root(), path, self.boundary()).ok_or_else(|| {
                invalid(
                    format!("path {path:?} escapes the immutable repository"),
                    span,
                )
            })?;
            Ok(())
        };
        for dir in self
            .imports
            .locals
            .values()
            .chain(self.imports.aliases.values())
        {
            check(&dir.path, dir.span)?;
        }
        if let Some(entry) = self.get("build.entry") {
            check(entry.text("build.entry")?, entry.span)?;
        }
        if let Some(native) = self.get("build.native") {
            for path in native.list("build.native")? {
                check(path.text("build.native")?, path.span)?;
            }
        }
        Ok(())
    }

    pub(super) fn remote_package(&self) -> Option<Package> {
        let repo = self.repo.as_ref()?;
        let relative = self.root().strip_prefix(&repo.root.path).ok()?.to_str()?;
        let mut package = repo.package.clone();
        package.directory = if relative.is_empty() {
            ".".into()
        } else {
            relative.into()
        };
        package.id = package_id(&package.source, &package.revision, &package.directory);
        Some(package)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::artifact::lock::Lock;
    use std::fs;

    pub(super) fn repo() -> Rc<Repository> {
        let lock = Lock::parse(include_bytes!("../../../docs/schemas/examples/mod.lock")).unwrap();
        let root = Scratch::new(&std::env::temp_dir()).unwrap();
        fs::write(root.path.join("mod.mwy"), "->export:{}").unwrap();
        Rc::new(Repository {
            root,
            package: lock.packages[0].clone(),
        })
    }

    #[test]
    pub(super) fn paths_cannot_escape_the_selected_repository_even_if_unused() {
        let repo = repo();
        let outside = repo.root.path.join("../another/mod.mwy");
        let err = Manifest::remote(outside, repo.clone()).err().unwrap();
        assert_eq!(err.errors[0].code, "E505");
        for source in [
            r#"->import:{->local:{->path:"../external"}}"#,
            r#"->import:{->aliases:{->wire:"sub/../../private"}}"#,
            r#"->build:{->native:["../lib.a"]}"#,
            r#"->build:{->entry:"../main.mwy"}"#,
        ] {
            let path = repo.root.path.join("mod.mwy");
            fs::write(&path, source).unwrap();
            let err = Manifest::remote(path.clone(), repo.clone()).err().unwrap();
            assert_eq!(err.path, PathBuf::from(&repo.package.id).join("mod.mwy"));
            assert_eq!(err.source, source);
            assert_eq!(fs::read_to_string(&path).unwrap(), source);
            assert_eq!(err.errors[0].code, "E505");
            assert!(err.errors[0].message.contains("escapes"));
        }
    }

    #[test]
    pub(super) fn sibling_packages_keep_repository_identity_and_distinct_keys() {
        let repo = repo();
        let root = &repo.root.path;
        let package = Manifest::remote(root.join("mod.mwy"), repo.clone()).unwrap();
        assert_eq!(package.remote_package().unwrap(), repo.package);
        fs::create_dir(root.join("src")).unwrap();
        let path = root.join("src/mod.mwy");
        fs::write(
            &path,
            r#"->import:{->local:{->path:"../sibling"}};->export:{}"#,
        )
        .unwrap();
        let child = Manifest::remote(path, repo.clone()).unwrap();
        let key = child.remote_package().unwrap();
        assert_eq!(key.source, repo.package.source);
        assert_eq!(key.revision, repo.package.revision);
        assert_eq!(key.digest, repo.package.digest);
        assert_ne!(key.id, repo.package.id);
        assert_eq!(key.directory, "src");
        assert_eq!(
            modules::normalize(child.root(), "../../file", child.boundary()),
            None
        );
        assert_eq!(
            modules::normalize(child.root(), "../file", child.boundary()).unwrap(),
            root.join("file")
        );
    }
}
