use super::{Constant, Fields, Kind, Node, Result, invalid};

pub(super) fn validate(fields: &Fields, parent: Option<&Fields>) -> Result<()> {
    let scoped = parent.is_some();
    for (name, value) in fields {
        let path = format!("gatostyle.{name}");
        match name.as_str() {
            "preset" if !scoped => {
                value.choice(&path, &["structured", "compact", "minimal", "none"])?
            }
            "fail_on" => value.choice(&path, &["hint", "warning", "error"])?,
            "format" => layout(value.fields(&path)?)?,
            "rules" => super::rules::validate(value.fields(&path)?)?,
            "custom" => {
                let base = parent
                    .and_then(|root| root.get("custom"))
                    .map(|v| v.fields(&path))
                    .transpose()?;
                super::custom::validate(value.fields(&path)?, base)?;
            }
            "exclude" if !scoped => paths(value, &path)?,
            "paths" if scoped => paths(value, "gatostyle.overrides.paths")?,
            "overrides" if !scoped => {
                for item in value.list(&path)? {
                    let options = item.fields(&path)?;
                    if !options.contains_key("paths") {
                        return Err(invalid("missing gatostyle.overrides.paths", item.span));
                    }
                    validate(options, Some(fields))?;
                }
            }
            _ => return Err(invalid(format!("unexpected field {path}"), value.span)),
        }
    }
    Ok(())
}

pub(super) fn paths(value: &Node, path: &str) -> Result<()> {
    for item in value.list(path)? {
        item.local_path(path)?;
    }
    Ok(())
}

pub(super) fn layout(fields: &Fields) -> Result<()> {
    for (name, value) in fields {
        let path = format!("gatostyle.format.{name}");
        match name.as_str() {
            "enabled" | "final_newline" => {
                value.boolean(&path)?;
            }
            "indent" => value.choice(&path, &["spaces", "tabs", "none"])?,
            "line_width" if value.null() => {}
            "indent_size" | "line_width" | "max_inline_statements" | "blank_lines" => {
                value.integer(&path, u64::from(name != "blank_lines"), u32::MAX.into())?;
            }
            "semicolons" => value.choice(&path, &["needed", "always", "preserve"])?,
            "blocks" => value.choice(&path, &["expanded", "single", "small", "preserve"])?,
            "braces" => value.choice(&path, &["same_line", "next_line"])?,
            "chains" => value.choice(&path, &["fit", "vertical", "preserve"])?,
            "line_endings" => value.choice(&path, &["lf", "crlf", "preserve"])?,
            "trailing_whitespace" => value.choice(&path, &["remove", "preserve"])?,
            "spacing" => spacing(value, &path)?,
            _ => return Err(invalid(format!("unknown field {path}"), value.span)),
        }
    }
    Ok(())
}

pub(super) fn spacing(value: &Node, path: &str) -> Result<()> {
    if matches!(value.kind.as_ref(), Kind::Scalar(Constant::Bool(_), _)) {
        return Ok(());
    }
    for (name, item) in value.fields(path)? {
        let key = format!("{path}.{name}");
        if !matches!(
            name.as_str(),
            "bindings"
                | "annotations"
                | "type_tests"
                | "ascriptions"
                | "type_arguments"
                | "binary"
                | "emissions"
                | "tasks"
                | "commas"
                | "matchers"
                | "blocks"
                | "delimiters"
        ) {
            return Err(invalid(format!("unknown field {key}"), item.span));
        }
        item.boolean(&key)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::tests::evaluate_source;

    #[test]
    pub(super) fn layout_choices_are_checked_in_project_and_path_policy() {
        evaluate_source(r#"->gatostyle:{
            ->preset:"minimal";->fail_on:"error";->exclude:["./tmp","./generated"]
            ->format:{->enabled:false;->indent:"tabs";->indent_size:8;->line_width:null
                ->spacing:false;->semicolons:"needed";->blocks:"small";->max_inline_statements:2
                ->braces:"next_line";->chains:"fit";->blank_lines:0;->line_endings:"crlf"
                ->final_newline:true;->trailing_whitespace:"remove"}
            ->overrides:[{->paths:["src"];->format:{->spacing:{->tasks:true;->type_arguments:false}}}]
        }"#).unwrap();
    }

    #[test]
    pub(super) fn invalid_layout_never_falls_back_to_the_preset() {
        for field in [
            "preset:\"wide\"",
            "fail_on:\"off\"",
            "extent:[]",
            "paths:[]",
            "format:{->indent_size:0}",
            "format:{->line_width:0}",
            "format:{->spacing:1}",
            "format:{->spacing:{->calls:false}}",
            "format:{->spacing:{->tasks:0}}",
            "format:{->blank_lines:-1}",
            "format:{->max_inline_statements:4_294_967_296}",
            "format:{->enabled:false;->blocks:\"no\"}",
            "exclude:[\"../repo\"]",
            "overrides:[{}]",
            "overrides:[{->paths:[\"./src\"];->preset:\"compact\"}]",
            "overrides:[{->paths:[\"./tests\"];->overrides:[]}]",
            "overrides:[{->paths:[\"./src\"];->format:{->chains:true}}]",
        ] {
            let source = format!("->gatostyle:{{->{field}}}");
            let err = evaluate_source(&source).err().unwrap();
            assert_eq!(err.code, "E505", "{source}: {err:?}");
            assert!(err.message.contains("gatostyle"), "{err:?}");
        }
    }
}
