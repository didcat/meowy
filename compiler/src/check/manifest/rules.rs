use super::{Fields, Node, Result, invalid};

pub(super) const LEVELS: &[&str] = &["off", "hint", "warning", "error"];

pub(super) fn validate(rules: &Fields) -> Result<()> {
    for (name, rule) in rules {
        let path = format!("gatostyle.rules.{name}");
        let repair = match name.as_str() {
            "call_form"
            | "bindings"
            | "type_annotations"
            | "redundant_ascription"
            | "immutable_bindings" => true,
            "naming" | "unused_binding" | "discarded_primary" | "shadowing" | "scope_depth"
            | "unchecked_reason" | "allocation" | "task_capture" => false,
            _ => return Err(invalid(format!("unknown rule {path}"), rule.span)),
        };
        for (field, value) in rule.fields(&path)? {
            let key = format!("{path}.{field}");
            match (name.as_str(), field.as_str()) {
                (_, "level") => value.choice(&key, LEVELS)?,
                (_, "fix") if repair => value.choice(&key, &["manual", "safe"])?,
                (_, "fix") => value.choice(&key, &["manual"])?,
                ("call_form", "prefer") => value.choice(&key, &["call", "dispatch"])?,
                ("bindings", "prefer") => value.choice(&key, &["named", "inline"])?,
                ("type_annotations", "prefer") => value.choice(&key, &["explicit", "inferred"])?,
                ("bindings", "min_depth") | ("scope_depth", "max") => {
                    value.integer(&key, 1, u32::MAX.into())?;
                }
                ("naming", "values" | "types" | "parameters" | "fields") => {
                    value.choice(
                        &key,
                        &[
                            "snake_case",
                            "lowerCamelCase",
                            "UpperCamelCase",
                            "UPPER_SNAKE_CASE",
                            "any",
                        ],
                    )?;
                }
                ("naming" | "shadowing", "allow") => {
                    for item in value.list(&key)? {
                        item.text(&key)?;
                    }
                }
                ("unused_binding", "ignore_prefix") => {
                    value.text(&key)?;
                }
                ("unchecked_reason", "require_comment") => {
                    value.boolean(&key)?;
                }
                ("allocation", "allow") => {
                    for item in value.list(&key)? {
                        callee(&key, item)?;
                    }
                }
                _ => return Err(invalid(format!("unknown field {key}"), value.span)),
            }
        }
    }
    Ok(())
}

pub(super) fn callee(path: &str, value: &Node) -> Result<()> {
    let fields = value.fields(path)?;
    for name in ["module", "export"] {
        let key = format!("{path}.{name}");
        let node = fields
            .get(name)
            .ok_or_else(|| invalid(format!("missing {key}"), value.span))?;
        let text = node.text(&key)?;
        let valid = if name == "export" {
            text.split('.').all(|part| {
                crate::lexer::lex(part).is_ok_and(|tokens| tokens.len() == 2 && tokens[0].is_name())
            })
        } else {
            !text.is_empty()
                && !text.contains(['\\', '\0'])
                && !text.starts_with('/')
                && !text.contains("://")
        };
        if !valid {
            return Err(invalid(format!("invalid {key}"), node.span));
        }
    }
    if let Some((key, node)) = fields
        .iter()
        .find(|(k, _)| !matches!(k.as_str(), "module" | "export"))
    {
        return Err(invalid(format!("unknown field {path}.{key}"), node.span));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::tests::evaluate_source;

    #[test]
    pub(super) fn accepts_documented_rule_options_and_report_only_settings() {
        evaluate_source(
            r#"->gatostyle:{->rules:{
            ->call_form:{->prefer:"dispatch";->fix:"safe"}
            ->bindings:{->level:"hint";->prefer:"named";->min_depth:2}
            ->type_annotations:{->prefer:"explicit"}
            ->redundant_ascription:{->fix:"safe"};->immutable_bindings:{->fix:"safe"}
            ->naming:{->fields:"UpperCamelCase";->types:"any";->allow:["ID"]}
            ->unused_binding:{->ignore_prefix:"_"};->discarded_primary:{->fix:"manual"}
            ->shadowing:{->allow:["name"]};->scope_depth:{->max:4}
            ->unchecked_reason:{->require_comment:true}
            ->allocation:{->allow:[{->module:"strings";->export:"copy"}]}
            ->task_capture:{->level:"warning"}
        }}"#,
        )
        .unwrap();
    }

    #[test]
    pub(super) fn rejects_unknown_incompatible_and_malformed_rule_options() {
        for rule in [
            "invented:{}",
            "scope_depth:{->max:0}",
            "naming:{->fix:\"safe\"}",
            "shadowing:{->allow:[1]}",
            "call_form:{->level:\"fatal\"}",
            "bindings:{->min_depth:4294967296}",
            "bindings:{->max:4}",
            "unused_binding:{->ignore_prefix:true}",
            "naming:{->parameters:\"camel\"}",
            "allocation:{->allow:[{}]}",
            r#"allocation:{->allow:[{->module:"strings";->export:"a..b"}]}"#,
            r#"allocation:{->allow:[{->module:"strings";->export:"a";->extra:1}]}"#,
        ] {
            let source = format!("->gatostyle:{{->rules:{{->{rule}}}}}");
            let err = evaluate_source(&source).err().unwrap();
            assert_eq!(err.code, "E505", "{source}: {err:?}");
            assert!(err.message.contains("gatostyle.rules"), "{err:?}");
        }
    }
}
