use super::{Failure, File, Graph, MAX_BYTES, MAX_DEPTH, MAX_EDGES, MAX_FILES, MAX_SOURCE};
use crate::ast::Span;
use crate::diagnostic::Diagnostic;
use crate::project::Packages;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Location {
    pub(super) package: usize,
    pub(super) path: PathBuf,
}

pub(crate) struct Loader<'a> {
    pub(crate) packages: Option<&'a Packages>,
    pub(crate) entry: &'a Path,
    pub(crate) graph: Graph,
    pub(super) ids: BTreeMap<Location, usize>,
    pub(crate) active: Vec<usize>,
    pub(crate) context: Option<PathBuf>,
    pub(crate) bytes: usize,
    pub(crate) edges: usize,
}

impl<'a> Loader<'a> {
    pub(crate) fn new(entry: &'a Path, packages: Option<&'a Packages>) -> Self {
        Self {
            packages,
            entry,
            graph: Graph {
                files: Vec::new(),
                additional: BTreeMap::new(),
                order: Vec::new(),
                imports: BTreeMap::new(),
            },
            ids: BTreeMap::new(),
            active: Vec::new(),
            context: entry.parent().and_then(super::manifest),
            bytes: 0,
            edges: 0,
        }
    }

    pub(crate) fn load(mut self, entry: &Path, source: &str) -> Result<Graph, Failure> {
        self.visit(
            Location {
                package: 0,
                path: entry.to_path_buf(),
            },
            source.to_owned(),
        )?;
        Ok(self.graph)
    }

    pub(super) fn visit(&mut self, location: Location, source: String) -> Result<(), Failure> {
        let label = self.label(&location);
        let Location { package, path } = location;
        let base = self.bytes;
        if source.len() > MAX_SOURCE || self.bytes + source.len() + 1 > MAX_BYTES {
            return Err(Failure {
                path: label,
                source,
                errors: vec![Diagnostic::unsupported(
                    "file-module source budget exhausted",
                    Span::default(),
                )],
            });
        }
        self.bytes += source.len() + 1;
        let manifest = self
            .packages
            .map(|packages| &packages.manifests[package])
            .filter(|input| input.path == path);
        let mut helpers = Vec::new();
        let parsed = crate::parser::parse_documented_at(&source, base)
            .and_then(|parsed| {
                if manifest.is_some() {
                    super::facade::select(parsed, &mut helpers).map_err(|error| vec![error])
                } else {
                    Ok(parsed)
                }
            })
            .map_err(|mut errors| {
                for error in &mut errors {
                    error.span.start = error.span.start.saturating_sub(base);
                    error.span.end = error.span.end.saturating_sub(base);
                }
                Failure {
                    path: label.clone(),
                    source: source.clone(),
                    errors,
                }
            })?;
        let facade = manifest.map(|input| {
            let export = input.get("export").expect("selected export block");
            let crate::check::manifest::Kind::Facade(outer) = export.kind.as_ref() else {
                unreachable!("checked export scope")
            };
            outer.clone()
        });
        let id = self.graph.files.len();
        self.ids.insert(
            Location {
                package,
                path: path.clone(),
            },
            id,
        );
        self.graph.files.push(File {
            package,
            label,
            path,
            source,
            base,
            parsed,
            facade,
            helpers,
        });
        let block = &self.graph.files[id].parsed.block;
        let imports = if self.packages.is_some() {
            super::discover::project_imports(block)
        } else {
            super::discover::imports(block)
        }
        .map_err(|error| self.graph.files[id].failure(error))?;
        self.active.push(id);
        for (name, span) in imports {
            if self.edges >= MAX_EDGES {
                return Err(self.graph.files[id].failure(Diagnostic::unsupported(
                    "file-module import budget exhausted",
                    span,
                )));
            }
            self.edges += 1;
            let target = self.resolve(id, &name, span)?;
            if self.is_entry(&target) {
                return Err(self.graph.files[id].failure(Diagnostic::new(
                    "E506",
                    format!(
                        "import {name:?} selects the application entry {}",
                        self.label(&target).display()
                    ),
                    span,
                )));
            }
            let target_id = if let Some(target_id) = self.ids.get(&target).copied() {
                if self.active.contains(&target_id) {
                    let mut chain = self
                        .active
                        .iter()
                        .map(|id| self.graph.files[*id].label.display().to_string())
                        .collect::<Vec<_>>();
                    chain.push(self.label(&target).display().to_string());
                    return Err(self.graph.files[id].failure(Diagnostic::new(
                        "E502",
                        format!("import cycle through {name:?}: {}", chain.join(" -> ")),
                        span,
                    )));
                }
                target_id
            } else {
                if self.graph.files.len() >= MAX_FILES || self.active.len() >= MAX_DEPTH {
                    return Err(self.graph.files[id].failure(Diagnostic::unsupported(
                        "file-module graph budget exhausted",
                        span,
                    )));
                }
                let source = self.read(id, &target, span)?;
                let target_id = self.graph.files.len();
                self.visit(target, source)?;
                target_id
            };
            self.graph.imports.insert(span.start, target_id);
        }
        self.active.pop();
        self.graph.order.push(id);
        Ok(())
    }

    pub(super) fn label(&self, target: &Location) -> PathBuf {
        self.packages.map_or_else(
            || target.path.clone(),
            |packages| packages.manifests[target.package].label(&target.path),
        )
    }

    pub(super) fn is_entry(&self, target: &Location) -> bool {
        let Some(packages) = self.packages else {
            return false;
        };
        if target.package == 0 {
            return self.entry == target.path;
        }
        let input = &packages.manifests[target.package];
        input
            .get("build.entry")
            .and_then(|entry| entry.text("build.entry").ok())
            .and_then(|entry| fs::canonicalize(input.root().join(entry)).ok())
            .is_some_and(|entry| entry == target.path)
    }

    pub(super) fn resolve(&self, id: usize, name: &str, span: Span) -> Result<Location, Failure> {
        let file = &self.graph.files[id];
        let base = file.path.parent().unwrap_or(Path::new("."));
        if let Some(packages) = self.packages {
            let package = file.package;
            if let Some(&target) = packages.edges[package].get(name) {
                let manifest = &packages.manifests[target];
                if manifest.get("export").is_none() {
                    return Err(file.failure(Diagnostic::new(
                        "E501",
                        format!(
                            "package {name:?} at {} has no export facade",
                            manifest.label(&manifest.path).display()
                        ),
                        span,
                    )));
                }
                return Ok(Location {
                    package: target,
                    path: manifest.path.clone(),
                });
            }
            return super::resolve::project(&packages.manifests[package], base, name, span)
                .map(|path| Location { package, path })
                .map_err(|error| file.failure(error));
        }
        let error = |message: String| {
            file.failure(Diagnostic::new(
                "E501",
                format!(
                    "cannot resolve import {name:?} from {}: {message}",
                    base.display()
                ),
                span,
            ))
        };
        if name.contains('\\') || Path::new(name).extension().is_none_or(|ext| ext != "mwy") {
            return Err(error(
                "relative imports require an exact .mwy file with / separators".into(),
            ));
        }
        let target = fs::canonicalize(base.join(name)).map_err(|err| error(err.to_string()))?;
        if !target.is_file() {
            return Err(error("target is not a regular file".into()));
        }
        if target.file_name().is_some_and(|name| name == "mod.mwy")
            || target.parent().and_then(super::manifest) != self.context
        {
            return Err(file.failure(Diagnostic::unsupported(
                "file imports across package manifest contexts",
                span,
            )));
        }
        Ok(Location {
            package: 0,
            path: target,
        })
    }

    pub(super) fn read(&self, id: usize, target: &Location, span: Span) -> Result<String, Failure> {
        let path = &target.path;
        if let Some(packages) = self.packages {
            let manifest = &packages.manifests[target.package];
            if path == &manifest.path {
                return Ok(manifest.source.clone());
            }
        }
        super::read(path).map_err(|mut error| {
            if error.code == "E001" {
                return Failure {
                    path: self.label(target),
                    source: String::new(),
                    errors: vec![error],
                };
            }
            error.span = span;
            self.graph.files[id].failure(error)
        })
    }
}
