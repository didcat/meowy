use super::{Action, Options, TARGET, report, report_at};
use crate::ast::Span;
use crate::check::Result;
use crate::diagnostic::Diagnostic;
use crate::modules;
use crate::project::Manifest;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub(super) fn entry(opts: &mut Options) -> std::result::Result<(PathBuf, Option<Manifest>), i32> {
    let explicit = !opts.entry.as_os_str().is_empty();
    let base = if explicit {
        fs::canonicalize(&opts.entry)
    } else {
        std::env::current_dir()
    }
    .map_err(|err| {
        report(
            opts,
            "",
            &Diagnostic::new(
                "E501",
                format!("cannot read {}: {err}", opts.entry.display()),
                Span::default(),
            ),
        );
        1
    })?;
    let dir = if explicit {
        base.parent().unwrap_or(&base)
    } else {
        &base
    };
    let project = if opts.standalone {
        None
    } else {
        modules::manifest(dir)
            .map(Manifest::load)
            .transpose()
            .map_err(|failure| {
                for error in &failure.errors {
                    report_at(opts, &failure.path, &failure.source, error);
                }
                1
            })?
    };
    let configured = if let Some(input) = &project {
        configure(opts, input).map_err(|error| {
            report_at(opts, &input.path, &input.source, &error);
            1
        })?
    } else {
        None
    };
    if let Err(error) = target(opts.target.as_deref().unwrap_or(TARGET), Span::default()) {
        report(opts, "", &error);
        return Err(1);
    }
    let entry = if explicit {
        base
    } else if let Some(path) = configured {
        opts.entry = path;
        fs::canonicalize(&opts.entry).map_err(|err| {
            let input = project.as_ref().unwrap();
            let span = input.get("build.entry").unwrap().span;
            report_at(
                opts,
                &input.path,
                &input.source,
                &Diagnostic::new(
                    "E501",
                    format!("cannot resolve build.entry {}: {err}", opts.entry.display()),
                    span,
                ),
            );
            1
        })?
    } else {
        eprintln!("meowy: supply an explicit .mwy file or set build.entry in mod.mwy");
        return Err(2);
    };
    if let Some(input) = &project {
        let owner = entry.parent().and_then(modules::manifest);
        if owner.as_ref().is_some_and(|path| path != &input.path) || entry == input.path {
            let span = input
                .get("build.entry")
                .map_or(Span::default(), |node| node.span);
            report_at(
                opts,
                &input.path,
                &input.source,
                &Diagnostic::unsupported("manifest or foreign project as application entry", span),
            );
            return Err(1);
        }
    }
    Ok((entry, project))
}

pub(super) fn target(name: &str, span: Span) -> Result<()> {
    if name != TARGET || !cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        return Err(Diagnostic::new(
            "E507",
            format!(
                "target '{name}' is unavailable; this bootstrap supports {TARGET} on Linux x86-64"
            ),
            span,
        ));
    }
    Ok(())
}

pub(super) fn configure(opts: &mut Options, input: &Manifest) -> Result<Option<PathBuf>> {
    if matches!(opts.action, Action::DocBuild | Action::DocCheck) {
        return Err(Diagnostic::unsupported(
            "project documentation",
            Span::default(),
        ));
    }
    if opts.release.is_none()
        && let Some(value) = input.get("build.profile")
    {
        opts.release = Some(value.text("build.profile")? == "release");
    }
    if opts.target.is_none()
        && let Some(value) = input.get("build.target")
    {
        target(value.text("build.target")?, value.span)?;
    }
    if let Some(value) = input.get("build.cpu") {
        let cpu = value.text("build.cpu")?;
        if cpu != "baseline" {
            return Err(Diagnostic::new(
                "E507",
                format!("build.cpu {cpu:?} is unavailable for {TARGET}; select baseline"),
                value.span,
            ));
        }
    }
    if !matches!(fs::symlink_metadata(input.root().join("mod.lock")), Err(err) if err.kind() == io::ErrorKind::NotFound)
    {
        return Err(Diagnostic::unsupported(
            "project lock verification",
            Span::default(),
        ));
    }
    if let Some((name, request)) = input.imports.remotes.first_key_value() {
        return Err(Diagnostic::new(
            "E503",
            format!(
                "missing root mod.lock selection for {name} from {} ({} {})",
                request.fetch, request.kind, request.selector
            ),
            request.span,
        ));
    }
    if let Some((name, dir)) = input
        .imports
        .aliases
        .iter()
        .chain(&input.imports.locals)
        .next()
    {
        return Err(Diagnostic::unsupported(
            format!("local import {name} from {}", dir.path),
            dir.span,
        ));
    }
    for key in [
        "export",
        "build.executor",
        "build.native",
        "build.link",
        "build.optimize",
        "build.debug_info",
    ] {
        if let Some(value) = input.get(key) {
            if key == "build.native" && value.list(key)?.is_empty() {
                continue;
            }
            return Err(Diagnostic::unsupported(
                format!("project setting {key}"),
                value.span,
            ));
        }
    }
    input
        .get("build.entry")
        .map(|node| {
            node.relative("build.entry")
                .map(|entry| input.root().join(Path::new(entry)))
        })
        .transpose()
}
