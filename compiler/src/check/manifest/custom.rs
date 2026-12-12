use super::{Fields, Node, Result, invalid, rules};

pub(super) fn validate(fields: &Fields, base: Option<&Fields>) -> Result<()> {
    for (name, rule) in fields {
        let path = format!("gatostyle.custom.{name}");
        let options = rule.fields(&path)?;
        for (key, value) in options {
            let key_path = format!("{path}.{key}");
            match key.as_str() {
                "level" => value.choice(&key_path, rules::LEVELS)?,
                "message" => {
                    if value.text(&key_path)?.is_empty() {
                        return Err(invalid(format!("empty {key_path}"), value.span));
                    }
                }
                "select" => select(&key_path, value)?,
                _ => return Err(invalid(format!("unknown field {key_path}"), value.span)),
            }
        }
        if !base.is_some_and(|base| base.contains_key(name)) {
            for key in ["message", "select"] {
                if !options.contains_key(key) {
                    return Err(invalid(format!("missing {path}.{key}"), rule.span));
                }
            }
        }
    }
    Ok(())
}

pub(super) fn select(path: &str, root: &Node) -> Result<()> {
    let mut pending = vec![root];
    while let Some(node) = pending.pop() {
        let fields = node.fields(path)?;
        if let Some(kind) = fields.get("node") {
            leaf(path, fields, kind)?;
            continue;
        }
        let Some((name, operand)) = fields.first_key_value().filter(|_| fields.len() == 1) else {
            return Err(invalid(
                format!("{path} requires a node or one combinator"),
                node.span,
            ));
        };
        let key = format!("{path}.{name}");
        match name.as_str() {
            "not" => pending.push(operand),
            "all" | "any" => {
                let children = operand.list(&key)?;
                if children.is_empty() {
                    return Err(invalid(format!("empty {key}"), operand.span));
                }
                pending.extend(children.iter().rev());
            }
            _ => return Err(invalid(format!("unknown selector {key}"), operand.span)),
        }
    }
    Ok(())
}

pub(super) fn leaf(path: &str, fields: &Fields, kind: &Node) -> Result<()> {
    let key = format!("{path}.node");
    kind.choice(&key, &["call", "binding", "block", "matcher"])?;
    let kind = kind.text(&key)?;
    for (name, value) in fields {
        let key = format!("{path}.{name}");
        match (kind, name.as_str()) {
            (_, "node") => {}
            ("call", "callee") => rules::callee(&key, value)?,
            ("block", "depth_above") => {
                value.integer(&key, 0, u32::MAX.into())?;
            }
            ("call", "allocates")
            | ("binding", "mutable" | "exported")
            | ("block", "unchecked")
            | ("matcher", "type_test") => {
                value.boolean(&key)?;
            }
            _ => return Err(invalid(format!("unexpected {key} on {kind}"), value.span)),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::tests::evaluate_source;

    #[test]
    pub(super) fn custom_rules_accept_nested_predicates_and_partial_overrides() {
        evaluate_source(r#"->gatostyle:{
            ->overrides:[{->paths:["./tests"];->custom:{->log:{->level:"hint"}}}]
            ->custom:{->log:{->level:"off";->message:"Use the logger."
                ->select:{->any:[
                    {->all:[{->node:"call";->callee:{->module:"debug";->export:"print"};->allocates:false},
                    {->not:{->node:"binding";->mutable:false;->exported:true}}]},
                    {->node:"block";->unchecked:true;->depth_above:0},
                    {->node:"matcher";->type_test:false}
                ]}
            }}
        }"#).unwrap();
    }

    #[test]
    pub(super) fn custom_rules_require_messages_and_exactly_one_valid_selector_shape() {
        for field in [
            "->level:\"off\"",
            "->fix:\"manual\"",
            "->message:\"\"",
            "->message:\"msg\";->select:{->node:\"call\";->mutable:true}",
            "->message:\"msg\";->select:{->node:\"call\";->callee:{->module:\"debug\"}}",
            "->message:\"msg\";->select:{->not:{->node:\"other\"}}",
            "->message:\"msg\";->select:{->any:[]}",
            "->message:\"msg\";->select:{->not:{};->all:[]}",
            "->message:\"msg\";->select:{->all:[{->node:\"block\";->depth_above:-1}]}",
            "->message:\"msg\";->select:{->node:\"matcher\";->type_test:1}",
        ] {
            let source = format!("->gatostyle:{{->custom:{{->probe:{{{field}}}}}}}");
            let err = evaluate_source(&source).err().unwrap();
            assert_eq!(err.code, "E505", "{source}: {err:?}");
            assert!(err.message.contains("gatostyle.custom.probe"), "{err:?}");
        }
    }
}
