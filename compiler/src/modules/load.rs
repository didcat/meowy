use super::{Failure, File, Graph, MAX_BYTES, MAX_DEPTH, MAX_EDGES, MAX_FILES, MAX_SOURCE};
use crate::ast::Span;
use crate::diagnostic::Diagnostic;
use crate::project::Manifest;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub(crate) struct Loader<'a> {
    pub(crate) project: Option<&'a Manifest>,
    pub(crate) entry: &'a Path,
    pub(crate) graph: Graph,
    pub(crate) ids: BTreeMap<PathBuf, usize>,
    pub(crate) active: Vec<usize>,
    pub(crate) context: Option<PathBuf>,
    pub(crate) bytes: usize,
    pub(crate) edges: usize,
}

impl<'a> Loader<'a> {
    pub(crate) fn new(entry: &'a Path, project: Option<&'a Manifest>) -> Self {
        Self {
            project,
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
        self.visit(entry.to_path_buf(), source.to_owned())?;
        Ok(self.graph)
    }

    pub(crate) fn visit(&mut self, path: PathBuf, source: String) -> Result<(), Failure> {
        let base = self.bytes;
        if source.len() > MAX_SOURCE || self.bytes + source.len() + 1 > MAX_BYTES {
            return Err(Failure {
                path,
                source,
                errors: vec![Diagnostic::unsupported(
                    "file-module source budget exhausted",
                    Span::default(),
                )],
            });
        }
        self.bytes += source.len() + 1;
        let facade = self.project.is_some_and(|input| input.path == path);
        let parsed = crate::parser::parse_documented_at(&source, base)
            .and_then(|parsed| {
                if facade {
                    super::facade::select(parsed).map_err(|error| vec![error])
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
                    path: path.clone(),
                    source: source.clone(),
                    errors,
                }
            })?;
        let id = self.graph.files.len();
        self.ids.insert(path.clone(), id);
        self.graph.files.push(File {
            path,
            source,
            base,
            parsed,
            facade,
        });
        let block = &self.graph.files[id].parsed.block;
        let imports = if self.project.is_some() {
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
            if self.project.is_some() && target == self.entry {
                return Err(self.graph.files[id].failure(Diagnostic::new(
                    "E506",
                    format!(
                        "import {name:?} selects the application entry {}",
                        target.display()
                    ),
                    span,
                )));
            }
            let target_id = if let Some(target_id) = self.ids.get(&target).copied() {
                if self.active.contains(&target_id) {
                    let mut chain = self
                        .active
                        .iter()
                        .map(|id| self.graph.files[*id].path.display().to_string())
                        .collect::<Vec<_>>();
                    chain.push(target.display().to_string());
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

    pub(crate) fn resolve(&self, id: usize, name: &str, span: Span) -> Result<PathBuf, Failure> {
        let file = &self.graph.files[id];
        let base = file.path.parent().unwrap_or(Path::new("."));
        if let Some(project) = self.project {
            return super::resolve::project(project, base, name, span)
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
        Ok(target)
    }

    pub(crate) fn read(&self, id: usize, path: &Path, span: Span) -> Result<String, Failure> {
        super::read(path).map_err(|mut error| {
            if error.code == "E001" {
                return Failure {
                    path: path.to_owned(),
                    source: String::new(),
                    errors: vec![error],
                };
            }
            error.span = span;
            self.graph.files[id].failure(error)
        })
    }
}
