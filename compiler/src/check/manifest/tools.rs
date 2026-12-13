use super::{Constant, Fields, Kind, Node, Result, invalid};
use std::path::{Path, PathBuf};

impl Node {
    pub(super) fn null(&self) -> bool {
        matches!(self.kind.as_ref(), Kind::Scalar(Constant::Null, _))
    }

    pub(crate) fn local_path(&self, path: &str) -> Result<PathBuf> {
        let text = self.relative(path)?;
        let mut result = PathBuf::new();
        if !text.contains(['*', '?', '[', ']']) {
            for part in text.split('/') {
                match part {
                    "" | "." => {}
                    ".." if result.pop() => {}
                    ".." => return Err(invalid(format!("{path} escapes the project"), self.span)),
                    _ => result.push(part),
                }
            }
            return Ok(result);
        }
        Err(invalid(format!("{path} cannot contain globs"), self.span))
    }
}

pub(super) fn validate(name: &str, config: &Node) -> Result<()> {
    let fields = config.fields(name)?;
    let key = format!("{name}.version");
    let version = fields
        .get("version")
        .ok_or_else(|| invalid(format!("missing {key}"), config.span))?;
    version.integer(&key, 1, 1)?;
    if name == "test" {
        return test(fields);
    }
    let mut formatting = true;
    for (name, value) in fields {
        let path = format!("lsp.{name}");
        match name.as_str() {
            "version" => {}
            "enabled" | "format_on_save" => {
                value.boolean(&path)?;
            }
            "toolchain" => {
                if !value.null() {
                    let text = value.text(&path)?;
                    if text.is_empty()
                        || text == "latest"
                        || text.contains(['*', '^', '~', '<', '>', '=', '|', '\0'])
                        || text.contains(char::is_whitespace)
                    {
                        return Err(invalid(
                            "lsp.toolchain requires an exact distribution version",
                            value.span,
                        ));
                    }
                }
            }
            "trace" => value.choice(&path, &["off", "messages", "verbose"])?,
            "check" | "index" | "diagnostics" | "features" => {
                for (field, node) in value.fields(&path)? {
                    let key = format!("{path}.{field}");
                    if key == "lsp.features.formatting" {
                        formatting = node.boolean(&key)?;
                    } else {
                        nested(&key, node)?;
                    }
                }
            }
            _ => return Err(invalid(format!("unknown field {path}"), value.span)),
        }
    }
    if !formatting
        && let Some(save) = fields.get("format_on_save")
        && save.boolean("lsp.format_on_save")?
    {
        return Err(invalid(
            "lsp.format_on_save requires lsp.features.formatting",
            save.span,
        ));
    }
    Ok(())
}

pub(super) fn test(fields: &Fields) -> Result<()> {
    for (name, value) in fields {
        let path = format!("test.{name}");
        match name.as_str() {
            "version" => {}
            "paths" => {
                for item in value.list(&path)? {
                    let file = item.local_path(&path)?;
                    if file.extension().is_some_and(|ext| ext == "mwy")
                        && !file.to_string_lossy().ends_with("_test.mwy")
                    {
                        return Err(invalid("test.paths files must end in _test.mwy", item.span));
                    }
                }
            }
            "timeout_ms" if value.null() => {}
            "processes" | "timeout_ms" | "output_bytes" => {
                value.integer(&path, 1, u32::MAX.into())?;
            }
            "seed" => {
                value.integer(&path, 0, u64::MAX)?;
            }
            "fail_fast" | "allow_empty" => {
                value.boolean(&path)?;
            }
            _ => return Err(invalid(format!("unknown field {path}"), value.span)),
        }
    }
    Ok(())
}

pub(super) fn nested(path: &str, node: &Node) -> Result<()> {
    match path {
        "lsp.check.trigger" => node.choice(path, &["change", "save", "manual"])?,
        "lsp.check.scope" => node.choice(path, &["project", "open"])?,
        "lsp.check.debounce_ms" => {
            node.integer(path, 0, 5000)?;
        }
        "lsp.diagnostics.max_per_file" => {
            node.integer(path, 1, 10_000)?;
        }
        "lsp.index.max_file_bytes" => {
            node.integer(path, 1, u32::MAX.into())?;
        }
        "lsp.index.exclude" => {
            for item in node.list(path)? {
                let file = item.local_path(path)?;
                if file.as_os_str().is_empty() || file == Path::new("mod.mwy") {
                    return Err(invalid(
                        "lsp.index.exclude cannot exclude mod.mwy",
                        item.span,
                    ));
                }
            }
        }
        "lsp.diagnostics.style"
        | "lsp.features.completion"
        | "lsp.features.hover"
        | "lsp.features.signature_help"
        | "lsp.features.definition"
        | "lsp.features.references"
        | "lsp.features.rename"
        | "lsp.features.document_symbols"
        | "lsp.features.workspace_symbols"
        | "lsp.features.semantic_tokens"
        | "lsp.features.inlay_hints"
        | "lsp.features.folding"
        | "lsp.features.selection_ranges"
        | "lsp.features.code_actions"
        | "lsp.features.capture" => {
            node.boolean(path)?;
        }
        _ => return Err(invalid(format!("unknown field {path}"), node.span)),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::tests::evaluate_source;

    #[test]
    pub(super) fn tool_policies_accept_documented_boundaries_independently_of_the_build() {
        evaluate_source(
            r#"->test:{->version:1;->paths:["./tests","lib/../unit_test.mwy"]
            ->processes:1;->timeout_ms:null;->output_bytes:4_294_967_295;->fail_fast:false
            ->allow_empty:true;->seed:18_446_744_073_709_551_615}
            ->lsp:{->version:1;->toolchain:"0.0.1-beta.1+dev";->trace:"messages"
            ->check:{->scope:"open";->trigger:"save";->debounce_ms:0}
            ->index:{->exclude:["vendor"];->max_file_bytes:1}
            ->diagnostics:{->style:true;->max_per_file:10_000}
            ->format_on_save:true;->features:{->capture:true;->formatting:true}}"#,
        )
        .unwrap();
        evaluate_source(include_str!("../../../../docs/guide/mod.sample.mwy")).unwrap();
    }

    #[test]
    pub(super) fn tool_policies_reject_unknown_fields_and_conflicts_even_when_disabled() {
        for source in [
            "->test:{}",
            "->lsp:{}",
            "->test:{->version:2}",
            "->lsp:{->version:true}",
            "->test:{->version:1;->processes:0}",
            "->test:{->version:1;->seed:-1}",
            "->test:{->version:1;->timeout_ms:false}",
            "->test:{->version:1;->allow_empty:0}",
            r#"->test:{->version:1;->paths:["./../other"]}"#,
            r#"->test:{->version:1;->paths:["src/*.mwy"]}"#,
            r#"->test:{->version:1;->paths:["ordinary.mwy"]}"#,
            "->lsp:{->version:1;->enabled:false;->features:{->unknown:false}}",
            "->lsp:{->version:1;->check:{->debounce_ms:5001}}",
            "->lsp:{->version:1;->diagnostics:{->max_per_file:0}}",
            "->lsp:{->version:1;->features:{->formatting:false};->format_on_save:true}",
            r#"->lsp:{->version:1;->toolchain:"latest"}"#,
            r#"->lsp:{->version:1;->index:{->exclude:["lib/../mod.mwy"]}}"#,
        ] {
            assert_eq!(
                evaluate_source(source).err().unwrap().code,
                "E505",
                "{source}"
            );
        }
    }
}
