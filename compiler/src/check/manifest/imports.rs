use super::{Fields, Node, Result, invalid, source};
use crate::ast::Span;
use crate::diagnostic::Diagnostic;
use crate::foundation::Module;
use std::collections::BTreeMap;

#[derive(Default)]
pub(crate) struct Imports {
    pub(crate) aliases: BTreeMap<String, Directory>,
    pub(crate) locals: BTreeMap<String, Directory>,
    pub(crate) remotes: BTreeMap<String, Remote>,
}

pub(crate) struct Directory {
    pub(crate) path: String,
    pub(crate) span: Span,
}

pub(crate) struct Remote {
    pub(crate) fetch: String,
    pub(crate) kind: String,
    pub(crate) selector: String,
    pub(crate) span: Span,
}

pub(super) fn validate(fields: &Fields) -> Result<Imports> {
    let mut imports = Imports::default();
    if let Some(entries) = fields.get("aliases") {
        for (name, value) in entries.fields("import.aliases")? {
            check_name(name, value)?;
            let dir = directory(&format!("import.aliases.{name}"), value)?;
            imports.aliases.insert(name.clone(), dir);
        }
    }
    for (name, value) in fields {
        if name == "aliases" {
            continue;
        }
        check_name(name, value)?;
        if let Some(alias) = imports.aliases.get(name) {
            return Err(invalid(
                format!(
                    "import.{name} conflicts with import.aliases.{name} at {}..{}",
                    alias.span.start, alias.span.end
                ),
                value.span,
            ));
        }
        let path = format!("import.{name}");
        let package = value.fields(&path)?;
        if let Some(local) = package.get("path") {
            if package.len() != 1 {
                return Err(invalid(
                    format!("{path}.path must be the only setting of a local dependency"),
                    value.span,
                ));
            }
            let dir = directory(&format!("{path}.path"), local)?;
            imports.locals.insert(name.clone(), dir);
        } else {
            imports
                .remotes
                .insert(name.clone(), remote(&path, package, value.span)?);
        }
    }
    Ok(imports)
}

pub(super) fn remote(path: &str, package: &Fields, span: Span) -> Result<Remote> {
    let source = package
        .get("fetch")
        .ok_or_else(|| invalid(format!("missing {path}.path or {path}.fetch"), span))?;
    let fetch = source::fetch(source.text(&format!("{path}.fetch"))?).ok_or_else(|| {
        invalid(
            format!("invalid Git HTTPS source at {path}.fetch"),
            source.span,
        )
    })?;
    let mut selector = None;
    for (key, node) in package {
        match key.as_str() {
            "fetch" => {}
            "hash" | "tag" | "ref" => {
                if selector.is_some() {
                    return Err(invalid(
                        format!("{path} requires exactly one hash, tag or ref"),
                        node.span,
                    ));
                }
                let normalized = source::selector(key, node.text(&format!("{path}.{key}"))?)
                    .ok_or_else(|| {
                        invalid(format!("invalid Git selector at {path}.{key}"), node.span)
                    })?;
                selector = Some((key.clone(), normalized));
            }
            _ => return Err(invalid(format!("unknown field {path}.{key}"), node.span)),
        }
    }
    let (kind, selector) = selector.ok_or_else(|| {
        invalid(
            format!("{path} requires exactly one hash, tag or ref"),
            span,
        )
    })?;
    Ok(Remote {
        fetch,
        kind,
        selector,
        span,
    })
}

pub(super) fn check_name(name: &str, value: &Node) -> Result<()> {
    if Module::known(name) {
        return Err(Diagnostic::new(
            "E508",
            format!("import alias {name:?} conflicts with foundational module @\"{name}\""),
            value.span,
        ));
    }
    Ok(())
}

pub(super) fn directory(key: &str, value: &Node) -> Result<Directory> {
    let path = value.relative(key)?;
    if path.starts_with("~/") || path.split('/').any(|part| part.starts_with('$')) {
        return Err(invalid(
            format!("{key} cannot use environment expansion"),
            value.span,
        ));
    }
    Ok(Directory {
        path: path.to_owned(),
        span: value.span,
    })
}

#[cfg(test)]
mod tests {
    use super::super::tests::evaluate_source;

    #[test]
    pub(super) fn all_foundational_names_are_reserved_in_both_import_tables() {
        let reference = include_str!("../../../../docs/reference/stdlib/README.md");
        let mut count = 0;
        for row in reference.lines().filter(|row| row.starts_with("| `@")) {
            for import in row.split('|').nth(1).unwrap().split("@\"").skip(1) {
                let name = import.split('"').next().unwrap();
                count += 1;
                for body in [
                    format!("->{name}:{{->path:\"../lib\"}}"),
                    format!("->aliases:{{->{name}:\"./lib\"}}"),
                ] {
                    let source = format!("->import:{{{body}}}");
                    let err = evaluate_source(&source).err().unwrap();
                    assert_eq!(err.code, "E508", "{source}: {err:?}");
                    assert!(err.message.contains(name));
                }
            }
        }
        assert!(count >= 35);
    }

    #[test]
    pub(super) fn paths_and_packages_are_distinct_and_case_sensitive() {
        let source = r#"->import:{->aliases:{->Debug:"./lib";->2:"../shared"}
            ->geometry:{->path:"../geometry"}
            ->geometry_git:{->fetch:"https://example.com/geometry.git";->tag:"v1"}}"#;
        evaluate_source(source).unwrap();
        for item in [
            r#"aliases:{->dir:"/absolute"}"#,
            r#"aliases:{->dir:"$HOME/src"}"#,
            r#"aliases:{->dir:"https://example.com/path"}"#,
            "aliases:{->dir:0}",
            r#"x:{->path:"pkg"};->aliases:{->x:"src"}"#,
            r#"aliases:{->x:"src"};->x:{->path:"pkg"}"#,
            r#"x:{->path:"pkg";->tag:"main"}"#,
            "x:{}",
            "x:1",
            r#"x:{->fetch:"https://example.com/p.git"}"#,
            r#"x:{->fetch:"https://example.com/p.git";->tag:"a";->ref:"b"}"#,
            r#"x:{->fetch:"https://example.com/p.git";->branch:"a"}"#,
        ] {
            let source = format!("->import:{{->{item}}}");
            assert_eq!(
                evaluate_source(&source).err().unwrap().code,
                "E505",
                "{source}"
            );
        }
    }
}
