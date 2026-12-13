use super::{Constant, Fields, Kind, Node, Result, invalid};
use std::path::Path;

impl Node {
    pub(crate) fn text(&self, path: &str) -> Result<&str> {
        match self.kind.as_ref() {
            Kind::Scalar(Constant::String(value), _) => Ok(value),
            _ => Err(invalid(format!("expected a string at {path}"), self.span)),
        }
    }

    pub(crate) fn choice(&self, path: &str, choices: &[&str]) -> Result<()> {
        let value = self.text(path)?;
        if !choices.contains(&value) {
            return Err(invalid(
                format!("{path} must be one of {choices:?}, found {value:?}"),
                self.span,
            ));
        }
        Ok(())
    }

    pub(crate) fn boolean(&self, path: &str) -> Result<bool> {
        match self.kind.as_ref() {
            Kind::Scalar(Constant::Bool(value), _) => Ok(*value),
            _ => Err(invalid(format!("expected a boolean at {path}"), self.span)),
        }
    }

    pub(crate) fn integer(&self, path: &str, min: u64, max: u64) -> Result<u64> {
        if let Kind::Scalar(Constant::Int(n), _) = self.kind.as_ref()
            && let Ok(n) = u64::try_from(*n)
            && (min..=max).contains(&n)
        {
            return Ok(n);
        }
        Err(invalid(
            format!("expected an integer in {min}..{max} at {path}"),
            self.span,
        ))
    }

    pub(crate) fn list(&self, path: &str) -> Result<&[Node]> {
        match self.kind.as_ref() {
            Kind::List(list) => Ok(&list.items),
            _ => Err(invalid(format!("expected a list at {path}"), self.span)),
        }
    }

    pub(crate) fn relative(&self, path: &str) -> Result<&str> {
        let text = self.text(path)?;
        if text.is_empty()
            || text.contains(['\\', '\0'])
            || text.contains("://")
            || text.starts_with('/')
            || text.get(1..3) == Some(":/")
        {
            return Err(invalid(
                format!("{path} must be a relative path with / separators"),
                self.span,
            ));
        }
        Ok(text)
    }
}

pub(super) fn build(fields: &Fields) -> Result<()> {
    for (name, value) in fields {
        let path = format!("build.{name}");
        match name.as_str() {
            "entry" => {
                let entry = value.relative(&path)?;
                if !entry.ends_with(".mwy")
                    || Path::new(entry).extension().is_none_or(|ext| ext != "mwy")
                {
                    return Err(invalid(
                        "build.entry requires an exact .mwy file",
                        value.span,
                    ));
                }
            }
            "profile" => value.choice(&path, &["debug", "release"])?,
            "cpu" | "target" => {
                let text = value.text(&path)?;
                if text.trim().is_empty()
                    || text.contains('\0')
                    || (name == "cpu" && text == "native")
                {
                    return Err(invalid(format!("invalid {path} {text:?}"), value.span));
                }
            }
            "optimize" => value.choice(&path, &["none", "speed", "size", "smallest"])?,
            "debug_info" => value.choice(&path, &["embedded", "separate", "none"])?,
            "jobs" => {
                value.integer(&path, 1, u32::MAX.into())?;
            }
            "native" => {
                for node in value.list(&path)? {
                    node.relative(&path)?;
                }
            }
            "link" => link(value.fields(&path)?)?,
            "executor" => executor(value)?,
            _ => return Err(invalid(format!("unknown field {path}"), value.span)),
        }
    }
    Ok(())
}

pub(super) fn link(fields: &Fields) -> Result<()> {
    for (name, value) in fields {
        let path = format!("build.link.{name}");
        match name.as_str() {
            "mode" => value.choice(&path, &["platform", "shared", "static"])?,
            "dead_strip" => {
                value.boolean(&path)?;
            }
            "lto" => value.choice(&path, &["off", "thin", "full"])?,
            "icf" => value.choice(&path, &["off", "safe"])?,
            _ => return Err(invalid(format!("unknown field {path}"), value.span)),
        }
    }
    Ok(())
}

pub(super) fn executor(config: &Node) -> Result<()> {
    let fields = config.fields("build.executor")?;
    for (name, value) in fields {
        let path = format!("build.executor.{name}");
        match name.as_str() {
            "workers" | "max_tasks" | "stack_bytes" => {
                value.integer(&path, 1, u64::MAX)?;
            }
            "allocator" => value.choice(&path, &["system"])?,
            _ => return Err(invalid(format!("unknown field {path}"), value.span)),
        }
    }
    for name in ["workers", "max_tasks", "stack_bytes", "allocator"] {
        if !fields.contains_key(name) {
            return Err(invalid(
                format!("missing build.executor.{name}"),
                config.span,
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::tests::evaluate_source;

    #[test]
    pub(super) fn validates_complete_build_settings_before_capability_checks() {
        let source = r#"n:0xffff_ffff;->build:{
            ->entry:"./src/main.mwy";->cpu:"baseline";->target:"x86_64-unknown-linux-gnu"
            ->profile:"release";->optimize:"smallest";->jobs:n;->debug_info:"separate"
            ->native:["./lib/example.a"];->link:{->mode:"static";->dead_strip:true;->lto:"thin";->icf:"safe"}
            ->executor:{->workers:2;->max_tasks:64;->stack_bytes:65_536;->allocator:"system"}
        }"#;
        evaluate_source(source).unwrap();
        evaluate_source(r#"->build:{->target:"other";->cpu:"different"}"#).unwrap();
    }

    #[test]
    pub(super) fn rejects_invalid_policy_at_the_specific_setting() {
        for (setting, path) in [
            ("entry:1", "entry"),
            ("entry:\"/main.mwy\"", "entry"),
            ("entry:\"main\"", "entry"),
            ("native:[\"https://example.com/x.a\"]", "native"),
            ("native:\"lib.a\"", "native"),
            ("profile:\"fast\"", "profile"),
            ("cpu:\"native\"", "cpu"),
            ("target:null", "target"),
            ("jobs:0", "jobs"),
            ("jobs:-1", "jobs"),
            ("jobs:1.0", "jobs"),
            ("jobs:4_294_967_296", "jobs"),
            ("debug_info:true", "debug_info"),
            ("optimize:\"fast\"", "optimize"),
            ("unknown:null", "unknown"),
            ("link:{->mode:\"auto\"}", "link.mode"),
            ("link:{->dead_strip:1}", "link.dead_strip"),
            ("link:{->lto:true}", "link.lto"),
            ("link:{->icf:\"all\"}", "link.icf"),
            ("link:{->path:\"lib\"}", "link.path"),
            ("executor:{}", "executor.workers"),
            ("executor:{->stack_bytes:0}", "executor.stack_bytes"),
            ("executor:{->allocator:\"other\"}", "executor.allocator"),
        ] {
            let source = format!("->build:{{->{setting}}}");
            let err = evaluate_source(&source).err().unwrap();
            assert_eq!(err.code, "E505", "{source}: {err:?}");
            assert!(err.message.contains(&format!("build.{path}")), "{err:?}");
            assert!(
                err.span.start >= source.find(setting).unwrap() - 2,
                "{err:?}"
            );
        }
    }
}
