mod discover;
mod facade;
mod input;
mod load;
mod resolve;
mod snapshot;

pub(crate) use input::{manifest, read};
pub(crate) use resolve::normalize;

use crate::ast::{Block, Expr, ExprKind, Span, Stmt, StmtKind};
use crate::diagnostic::Diagnostic;
use crate::{hir, parser};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub(crate) const MAX_FILES: usize = 64;
pub(crate) const MAX_DEPTH: usize = 32;
pub(crate) const MAX_SOURCE: usize = 4 * 1024 * 1024;
pub(crate) const MAX_BYTES: usize = 16 * 1024 * 1024;
pub(crate) const MAX_EDGES: usize = 4096;

pub(crate) struct File {
    pub(crate) package: usize,
    pub(crate) label: PathBuf,
    pub(crate) path: PathBuf,
    pub(crate) source: String,
    pub(crate) base: usize,
    pub(crate) parsed: parser::Parsed,
    pub(crate) facade: Option<std::sync::Arc<crate::check::manifest::Facade>>,
    pub(super) helpers: Vec<Stmt>,
}

#[derive(Debug)]
pub(crate) struct Failure {
    pub(crate) path: PathBuf,
    pub(crate) source: String,
    pub(crate) errors: Vec<Diagnostic>,
}

pub(crate) struct Graph {
    pub(crate) files: Vec<File>,
    pub(crate) additional: BTreeMap<PathBuf, String>,
    pub(crate) order: Vec<usize>,
    pub(crate) imports: BTreeMap<usize, usize>,
}

impl File {
    pub(crate) fn local(&self, error: &Diagnostic) -> Diagnostic {
        Diagnostic::new(
            error.code,
            error.message.clone(),
            Span::new(
                error.span.start.saturating_sub(self.base),
                error.span.end.saturating_sub(self.base),
            ),
        )
    }

    pub(crate) fn failure(&self, error: Diagnostic) -> Failure {
        Failure {
            path: self.label.clone(),
            source: self.source.clone(),
            errors: vec![self.local(&error)],
        }
    }
}

impl Graph {
    pub(crate) fn load(entry: &Path, source: &str) -> Result<Self, Failure> {
        let entry = std::fs::canonicalize(entry).map_err(|error| Failure {
            path: entry.to_owned(),
            source: source.into(),
            errors: vec![Diagnostic::new(
                "E501",
                format!("cannot resolve entry: {error}"),
                Span::default(),
            )],
        })?;
        load::Loader::new(&entry, None).load(&entry, source)
    }

    pub(crate) fn project(
        entry: &Path,
        source: &str,
        packages: &crate::project::Packages,
    ) -> Result<Self, Failure> {
        let manifest = packages.root_manifest();
        let mut graph = load::Loader::new(entry, Some(packages)).load(entry, source)?;
        if let Some(lock) = &packages.lock {
            graph
                .additional
                .insert(manifest.root().join("mod.lock"), lock.source.clone());
        }
        for file in &graph.files {
            if file.facade.is_some() {
                let package = &packages.manifests[file.package];
                if let Some(value) = package.get("build.native")
                    && !value
                        .list("build.native")
                        .map_err(|err| package.failure(err))?
                        .is_empty()
                {
                    return Err(package.failure(Diagnostic::unsupported(
                        "dependency native inputs",
                        value.span,
                    )));
                }
            }
        }
        if manifest.get("export").is_some() {
            let facade =
                load::Loader::new(entry, Some(packages)).load(&manifest.path, &manifest.source)?;
            facade.verify(&packages.manifests)?;
            graph.check_facade(facade)?;
        }
        Ok(graph)
    }

    pub(crate) fn file(&self, span: Span) -> &File {
        self.files
            .iter()
            .rev()
            .find(|file| span.start >= file.base && span.start <= file.base + file.source.len())
            .unwrap_or(&self.files[0])
    }

    pub(crate) fn entry_result(
        &self,
        program: &hir::Program,
    ) -> Result<Option<hir::LocalId>, Diagnostic> {
        let entry = &self.files[0].parsed.block;
        let (storage, ty) = if self.files.len() == 1 {
            (None, &program.body.ty)
        } else {
            let invalid = || Diagnostic::unsupported("missing entry initializer", entry.span);
            let mut statement = program.body.stmts.last().ok_or_else(invalid)?;
            while let hir::Stmt::Statement { stmts, .. } = statement {
                statement = stmts.last().ok_or_else(invalid)?;
            }
            let hir::Stmt::Bind { id, value } = statement else {
                return Err(invalid());
            };
            if self.order.last() != Some(&0)
                || value.span != entry.span
                || !matches!(value.kind, hir::ExprKind::Block(_))
                || program.locals.get(*id) != Some(&value.ty)
            {
                return Err(invalid());
            }
            (Some(*id), &value.ty)
        };
        match ty.primary() {
            hir::Type::Null
            | hir::Type::Never
            | hir::Type::Int {
                bits: 32,
                signed: true,
            } => Ok(storage),
            actual => {
                let span = entry
                    .stmts
                    .iter()
                    .find_map(|stmt| match &stmt.kind {
                        StmtKind::Emit {
                            name: None,
                            label: None,
                            value,
                            ..
                        } => Some(value.span),
                        _ => None,
                    })
                    .unwrap_or(entry.span);
                Err(Diagnostic::new(
                    "E506",
                    format!(
                        "entry primary must be null or int32, found {}",
                        crate::documentation::model::type_name(actual)
                    ),
                    span,
                ))
            }
        }
    }

    pub(crate) fn compile(&self) -> Result<hir::Program, Vec<Diagnostic>> {
        if self.files.len() == 1 && self.files[0].facade.is_none() {
            return crate::compile(&self.files[0].source);
        }
        let mut docs = BTreeMap::new();
        let mut facades = BTreeMap::new();
        for file in &self.files {
            if !file.parsed.docs.is_empty() {
                let model =
                    crate::documentation::Model::at(&file.source, &file.parsed, file.base, false)
                        .map_err(|error| vec![error])?;
                docs.insert(file.parsed.block.span.start, model);
            }
        }
        let mut statements = Vec::new();
        let mut imports = BTreeMap::new();
        for (site, id) in &self.imports {
            imports.insert(*site, format!("\0module{id}"));
        }
        for id in &self.order {
            let file = &self.files[*id];
            let mut body = file.parsed.block.clone();
            if let Some(inputs) = &file.facade {
                let scope =
                    facade::prepare(inputs, &mut body, file.base).map_err(|err| vec![err])?;
                let facade = facade::bind(file, inputs, &body, scope).map_err(|err| vec![err])?;
                facades.insert(body.span.start, facade);
            }
            let value = Expr {
                kind: ExprKind::Block(body),
                span: file.parsed.block.span,
            };
            let kind = StmtKind::Bind {
                name: format!("\0module{id}"),
                ty: None,
                mutable: false,
                value,
            };
            statements.push(Stmt {
                kind,
                span: file.parsed.block.span,
            });
        }
        let block = Block {
            label: None,
            stmts: statements,
            span: self.files[0].parsed.block.span,
        };
        crate::check::check_imports(&block, None, imports, docs, facades)
            .map(|(program, _)| program)
    }
}

#[cfg(test)]
mod tests;
