use crate::ast::Span;
use crate::diagnostic::Diagnostic;
use crate::project::Manifest;
use std::fs;
use std::path::{Component, Path, PathBuf};

pub(super) fn project(
    input: &Manifest,
    base: &Path,
    name: &str,
    span: Span,
) -> Result<PathBuf, Diagnostic> {
    let relative = name.starts_with("./") || name.starts_with("../");
    let (prefix, suffix) = name.split_once('/').unwrap_or((name, ""));
    let alias = input.imports.aliases.get(prefix);
    let error = |code, reason: &str| {
        let context = match alias {
            Some(dir) => format!(
                "alias {prefix:?} maps to {:?} at {}:{}..{}, suffix {suffix:?}",
                dir.path,
                input.label(&input.path).display(),
                dir.span.start,
                dir.span.end
            ),
            None => format!("from {}", input.label(base).display()),
        };
        Diagnostic::new(
            code,
            format!("cannot resolve import {name:?} ({context}): {reason}"),
            span,
        )
    };
    let missing = |reason: &str| error("E501", reason);
    let foreign = |dir: &Path| super::manifest(dir).is_some_and(|path| path != input.path);
    if !relative && alias.is_none() {
        return Err(missing("undeclared package or source directory alias"));
    }
    if name.contains(['\\', '\0'])
        || !name.ends_with(".mwy")
        || Path::new(name).extension().is_none_or(|ext| ext != "mwy")
    {
        return Err(missing("expected an exact .mwy file with / separators"));
    }

    let (root, path) = if let Some(dir) = alias {
        let path = normalize(input.root(), &dir.path, input.boundary())
            .ok_or_else(|| missing("invalid alias root"))?;
        let root = fs::canonicalize(path).map_err(|err| missing(&err.to_string()))?;
        if input.boundary().is_some_and(|repo| !root.starts_with(repo)) {
            return Err(error("E505", "alias root escapes its repository"));
        }
        if !root.is_dir() {
            return Err(missing("alias root is not a directory"));
        }
        if foreign(&root) {
            return Err(error(
                "E505",
                "directory alias enters another package, use a path dependency",
            ));
        }
        let path = normalize(&root, suffix, Some(&root))
            .ok_or_else(|| missing("suffix escapes the alias root"))?;
        (Some(root), path)
    } else {
        (
            None,
            normalize(base, name, input.boundary())
                .ok_or_else(|| missing("invalid or escaping relative path"))?,
        )
    };
    let target = fs::canonicalize(path).map_err(|err| missing(&err.to_string()))?;
    if input
        .boundary()
        .is_some_and(|repo| !target.starts_with(repo))
    {
        return Err(missing("canonical target escapes the repository"));
    }
    if root.is_some_and(|root| !target.starts_with(root)) {
        return Err(missing("canonical target escapes the alias root"));
    }
    if !target.is_file() || target.file_name().is_some_and(|name| name == "mod.mwy") {
        return Err(missing("expected a source file distinct from the manifest"));
    }
    if target.parent().is_some_and(foreign) {
        return Err(error(
            if alias.is_some() { "E505" } else { "E501" },
            "import enters another package, use a path dependency",
        ));
    }
    Ok(target)
}

pub(crate) fn normalize(base: &Path, text: &str, boundary: Option<&Path>) -> Option<PathBuf> {
    if boundary.is_some_and(|root| !base.starts_with(root)) {
        return None;
    }
    let mut path = base.to_owned();
    for part in Path::new(text).components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                if Some(path.as_path()) == boundary {
                    return None;
                }
                path.pop();
            }
            Component::Normal(name) => path.push(name),
            _ => return None,
        }
    }
    Some(path)
}
