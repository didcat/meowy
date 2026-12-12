use super::{Failure, Graph};
use crate::ast::StmtKind;
use crate::check::manifest;
use crate::diagnostic::Diagnostic;
use crate::parser::Parsed;

pub(super) fn select(mut parsed: Parsed) -> Result<Parsed, Diagnostic> {
    let block = parsed
        .block
        .stmts
        .iter()
        .find_map(|stmt| {
            if let StmtKind::Emit {
                name: Some(name),
                value,
                ..
            } = &stmt.kind
                && name == "export"
            {
                return manifest::facade_block(value);
            }
            None
        })
        .ok_or_else(|| {
            Diagnostic::new("E501", "package has no export facade", parsed.block.span)
        })?;
    let span = block.span;
    parsed
        .docs
        .retain(|doc| doc.open.start >= span.start && doc.close.end <= span.end);
    parsed
        .marks
        .retain(|(_, mark)| mark.start >= span.start && mark.end <= span.end);
    parsed.block = block.clone();
    Ok(parsed)
}

impl Graph {
    pub(super) fn check_facade(&mut self, facade: Graph) -> Result<(), Failure> {
        for file in &facade.files {
            if let Some(other) = self.files.iter().find(|other| other.path == file.path)
                && file.source != other.source
            {
                return Err(file.failure(Diagnostic::new(
                    "E501",
                    "source changed while loading the project",
                    file.parsed.block.span,
                )));
            }
        }
        if let Err(errors) = facade.compile() {
            let error = errors.into_iter().next().expect("facade diagnostic");
            return Err(facade.file(error.span).failure(error));
        }
        for file in facade.files {
            if !self.files.iter().any(|other| other.path == file.path) {
                self.additional.insert(file.path, file.source);
            }
        }
        Ok(())
    }
}
