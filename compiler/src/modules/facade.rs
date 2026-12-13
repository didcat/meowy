use super::{
    Failure, Graph, MAX_FILES,
    load::{Loader, Location},
};
use crate::ast::{Block, Expr, ExprKind, StmtKind};
use crate::check::manifest;
use crate::diagnostic::Diagnostic;
use crate::parser::Parsed;
use crate::project::Packages;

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

pub(super) fn prepare(
    inputs: &manifest::Facade,
    block: &mut Block,
    base: usize,
) -> Result<crate::check::Scope, Diagnostic> {
    let mut scope = manifest::scope(&inputs.outer);
    if inputs.calls.is_empty() {
        return Ok(scope);
    }
    let mut visited = 0;
    let mut pending = Vec::new();
    expressions(block, &mut pending);
    while let Some(expr) = pending.pop() {
        let key = (expr.span.start - base, expr.span.end - base);
        if matches!(expr.kind, ExprKind::Call { .. })
            && let Some(result) = inputs.calls.get(&key)
        {
            let name = format!("\0result{}.{}", key.0, key.1);
            scope.values.insert(
                name.clone(),
                crate::check::Value::Manifest(result.kind.clone()),
            );
            expr.kind = ExprKind::Name(name);
            visited += 1;
            continue;
        }
        match &mut expr.kind {
            ExprKind::Unary { value, .. }
            | ExprKind::Field { value, .. }
            | ExprKind::Group(value) => pending.push(value),
            ExprKind::Binary { left, right, .. } => {
                pending.push(right);
                pending.push(left);
            }
            ExprKind::Index { value, index } => {
                pending.push(index);
                pending.push(value);
            }
            ExprKind::Block(inner) => expressions(inner, &mut pending),
            ExprKind::List(items) => pending.extend(items),
            ExprKind::Call { callee, args } => {
                pending.extend(args);
                pending.push(callee);
            }
            _ => {}
        }
    }
    if visited != inputs.calls.len() {
        return Err(Diagnostic::unsupported(
            "unmatched manifest call result",
            block.span,
        ));
    }
    Ok(scope)
}

pub(super) fn expressions<'a>(block: &'a mut Block, pending: &mut Vec<&'a mut Expr>) {
    for stmt in &mut block.stmts {
        match &mut stmt.kind {
            StmtKind::Bind { value, .. } | StmtKind::Emit { value, .. } | StmtKind::Expr(value) => {
                pending.push(value)
            }
            _ => {}
        }
    }
}

impl Graph {
    pub(crate) fn facades(packages: &Packages) -> Result<Self, Failure> {
        let root = packages.root_manifest();
        let entry = root
            .get("build.entry")
            .and_then(|item| item.text("build.entry").ok())
            .and_then(|name| root.root().join(name).canonicalize().ok())
            .unwrap_or_else(|| root.path.clone());
        let mut loader = Loader::new(&entry, Some(packages));
        for (package, manifest) in packages.manifests.iter().enumerate() {
            if manifest.get("export").is_none() {
                continue;
            }
            let location = Location {
                package,
                path: manifest.path.clone(),
            };
            if loader.ids.contains_key(&location) {
                continue;
            }
            if loader.ids.len() >= MAX_FILES {
                return Err(manifest.failure(Diagnostic::unsupported(
                    "facade graph budget exhausted",
                    crate::ast::Span::default(),
                )));
            }
            loader.visit(location, manifest.source.clone())?;
        }
        loader.graph.verify(&packages.manifests)?;
        loader.graph.check_declarations()?;
        Ok(loader.graph)
    }

    pub(super) fn check_declarations(&self) -> Result<(), Failure> {
        if !self.files.is_empty()
            && let Err(errors) = self.compile()
        {
            let error = errors.into_iter().next().expect("facade diagnostic");
            return Err(self.file(error.span).failure(error));
        }
        Ok(())
    }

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
        facade.check_declarations()?;
        for file in facade.files {
            if !self.files.iter().any(|other| other.path == file.path) {
                self.additional.insert(file.path, file.source);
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

    #[test]
    pub(super) fn checking_a_facade_consumes_computed_calls_without_runtime_functions() {
        let tmp = Scratch::new(&std::env::temp_dir()).unwrap();
        let path = tmp.path.join("mod.mwy");
        let text = "inc<int32>:(n<int32>){->n+1};->export:{->answer:inc(inc(40))}";
        fs::write(&path, text).unwrap();
        let packages = Packages::load(Manifest::load(path).unwrap()).unwrap();
        let graph = Graph::facades(&packages).unwrap();
        let file = &graph.files[0];
        let calls = &file.facade.as_ref().unwrap().calls;
        assert_eq!(calls.len(), 1);
        let (&(start, end), value) = calls.first_key_value().unwrap();
        assert_eq!(&file.source[start..end], "inc(inc(40))");
        assert_eq!(value.integer("answer", 1, 100).unwrap(), 42);
        assert!(graph.compile().unwrap().functions.is_empty());
        let StmtKind::Emit { value, .. } = &file.parsed.block.stmts[0].kind else {
            panic!("expected original emission");
        };
        assert!(matches!(value.kind, ExprKind::Call { .. }));
    }

    #[test]
    pub(super) fn each_facade_keeps_its_own_configuration_and_ordinary_files_keep_none() {
        let tmp = Scratch::new(&std::env::temp_dir()).unwrap();
        let manifest = tmp.path.join("mod.mwy");
        fs::write(
            &manifest,
            r#"->import:{->left:{->path:"left"};->right:{->path:"right"}}"#,
        )
        .unwrap();
        for name in ["left", "right"] {
            let dir = tmp.path.join(name);
            fs::create_dir(&dir).unwrap();
            fs::write(
                dir.join("mod.mwy"),
                format!(r#"label:"{name}";->export:{{->api:@"./api.mwy"}};later:0"#),
            )
            .unwrap();
            fs::write(dir.join("api.mwy"), "->n:1").unwrap();
        }
        let packages = Packages::load(Manifest::load(manifest).unwrap()).unwrap();
        let graph = Graph::facades(&packages).unwrap();
        assert_eq!(graph.files.len(), 4);
        for file in &graph.files {
            if file.path.ends_with("api.mwy") {
                assert!(file.facade.is_none());
                continue;
            }
            let scope = &file.facade.as_ref().unwrap().outer;
            assert_eq!(scope.len(), 1);
            let label = scope["label"].text("label").unwrap();
            assert!(file.path.parent().unwrap().ends_with(label));
            assert!(!file.parsed.block.stmts.is_empty());
        }
    }
}
