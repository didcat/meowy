mod deps;
mod expand;
mod git;
mod packages;
mod records;
mod remote;
mod selection;
pub(crate) use deps::{Change, resolve};
pub(crate) use packages::Packages;

use crate::check::Result;
use crate::check::manifest::{self, Fields, Kind, Node};
use crate::diagnostic::Diagnostic;
use crate::modules::{self, Failure};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub(crate) struct Manifest {
    pub(crate) path: PathBuf,
    pub(crate) source: String,
    pub(crate) fields: Fields,
    pub(crate) imports: manifest::imports::Imports,
    pub(in crate::project) repo: Option<std::rc::Rc<remote::Repository>>,
}

impl Manifest {
    pub(crate) fn load(path: PathBuf) -> std::result::Result<Self, Failure> {
        let source = modules::read(&path).map_err(|error| Failure {
            path: path.clone(),
            source: String::new(),
            errors: vec![error],
        })?;
        let (fields, imports) = crate::parser::parse(&source)
            .and_then(|block| manifest::evaluate(&block).map_err(|error| vec![error]))
            .map_err(|errors| Failure {
                path: path.clone(),
                source: source.clone(),
                errors,
            })?;
        let input = Self {
            path,
            source,
            fields,
            imports,
            repo: None,
        };
        input.tool_paths().map_err(|error| input.failure(error))?;
        Ok(input)
    }

    pub(crate) fn root(&self) -> &Path {
        self.path.parent().expect("manifest directory")
    }

    pub(crate) fn failure(&self, error: Diagnostic) -> Failure {
        Failure {
            path: self.label(&self.path),
            source: self.source.clone(),
            errors: vec![error],
        }
    }

    pub(crate) fn get(&self, key: &str) -> Option<&Node> {
        let mut parts = key.split('.');
        let mut value = self.fields.get(parts.next()?)?;
        for part in parts {
            let Kind::Fields(fields) = value.kind.as_ref() else {
                return None;
            };
            value = fields.get(part)?;
        }
        Some(value)
    }

    pub(crate) fn tool_paths(&self) -> Result<()> {
        for path in ["test.paths", "gatostyle.exclude", "lsp.index.exclude"] {
            if let Some(items) = self.get(path) {
                self.confined(items, path)?;
            }
        }
        if let Some(overrides) = self.get("gatostyle.overrides") {
            for item in overrides.list("gatostyle.overrides")? {
                let fields = item.fields("gatostyle.overrides")?;
                self.confined(&fields["paths"], "gatostyle.overrides.paths")?;
            }
        }
        Ok(())
    }

    pub(crate) fn confined(&self, items: &Node, key: &str) -> Result<()> {
        let root = self.root();
        for item in items.list(key)? {
            let relative = item.local_path(key)?;
            let invalid = || {
                manifest::invalid(
                    format!("invalid project path for {key}: {}", relative.display()),
                    item.span,
                )
            };
            let mut path = root.to_path_buf();
            for part in &relative {
                path.push(part);
                match fs::symlink_metadata(&path) {
                    Err(err) if err.kind() == io::ErrorKind::NotFound => break,
                    Err(_) => return Err(invalid()),
                    Ok(meta) if meta.is_symlink() => {
                        path = fs::canonicalize(path).map_err(|_| invalid())?;
                        if !path.starts_with(root) {
                            return Err(invalid());
                        }
                    }
                    Ok(_) => {}
                }
            }
            if key == "lsp.index.exclude" && (path == root || path == self.path) {
                return Err(invalid());
            }
            let dir = if path.is_dir() {
                path.as_path()
            } else {
                path.parent().unwrap_or(root)
            };
            if matches!(key, "test.paths" | "gatostyle.overrides.paths")
                && modules::manifest(dir).as_deref() != Some(&self.path)
            {
                return Err(invalid());
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::driver::Scratch;

    #[test]
    pub(super) fn reports_configuration_spans_against_the_original_manifest() {
        let tmp = Scratch::new(&std::env::temp_dir()).unwrap();
        let path = tmp.path.join("mod.mwy");
        let source = "#é#\n->build:{->jobs:0}";
        fs::write(&path, source).unwrap();
        let bad = Manifest::load(path.clone()).err().unwrap();
        assert_eq!(bad.path, path);
        assert_eq!(bad.source, source);
        let err = &bad.errors[0];
        assert_eq!(err.code, "E505");
        assert_eq!(&bad.source[err.span.start..err.span.end], "->jobs:0");

        fs::write(
            &path,
            r#"->test:{->version:1;->paths:["./tests/next_test.mwy"]}"#,
        )
        .unwrap();
        let input = Manifest::load(path.clone()).unwrap();
        fs::write(&path, "->test:{}").unwrap();
        assert_eq!(
            input
                .get("test.version")
                .unwrap()
                .integer("version", 1, 1)
                .unwrap(),
            1
        );
        assert!(input.source.contains("next_test.mwy"));
    }

    #[cfg(unix)]
    #[test]
    pub(super) fn canonical_tool_paths_cannot_escape_or_hide_the_owner() {
        let tmp = Scratch::new(&std::env::temp_dir()).unwrap();
        let root = tmp.path.join("app");
        let path = root.join("mod.mwy");
        fs::create_dir_all(root.join("pkg")).unwrap();
        fs::write(root.join("pkg/mod.mwy"), "").unwrap();
        for (from, to) in [("out", ".."), ("hidden", "mod.mwy"), ("local", "src")] {
            std::os::unix::fs::symlink(to, root.join(from)).unwrap();
        }
        fs::create_dir(root.join("src")).unwrap();
        fs::write(root.join("src/unit_test.mwy"), "").unwrap();
        for source in [
            r#"->test:{->version:1;->paths:["out/next_test.mwy"]}"#,
            r#"->test:{->version:1;->paths:["pkg"]}"#,
            r#"->lsp:{->version:1;->index:{->exclude:["hidden"]}}"#,
            r#"->gatostyle:{->exclude:["out"]}"#,
            r#"->gatostyle:{->overrides:[{->paths:["out/future"]}]}"#,
        ] {
            fs::write(&path, source).unwrap();
            let err = Manifest::load(path.clone()).err().unwrap();
            assert_eq!(err.errors[0].code, "E505", "{source}");
        }
        fs::write(&path, r#"->test:{->version:1;->paths:["src/unit_test.mwy"]};->gatostyle:{->overrides:[{->paths:["local/next.mwy"]}]}"#).unwrap();
        Manifest::load(path).unwrap();
    }
}
