mod tree;

use super::selection::Revision;

use crate::artifact::lock::Package;
use crate::ast::Span;
use crate::check::Result;
use crate::check::manifest::source;
use crate::diagnostic::Diagnostic;
use crate::driver::Scratch;
use std::env;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{ChildStdin, ChildStdout, Command, Stdio};

pub(super) fn tool(err: impl std::fmt::Display) -> Diagnostic {
    Diagnostic::new("B002", format!("Git object reader: {err}"), Span::default())
}

pub(super) fn unavailable(reason: &str) -> Diagnostic {
    Diagnostic::new("E501", reason, Span::default())
}

pub(super) fn repository(url: &str) -> Result<PathBuf> {
    let cache = env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| {
            env::var_os("HOME")
                .map(PathBuf::from)
                .filter(|p| p.is_absolute())
                .map(|p| p.join(".cache"))
        })
        .ok_or_else(|| unavailable("the local Git store has no cache directory"))?;
    let key = crate::artifact::digest(url.as_bytes());
    Ok(cache.join("meowy/git").join(&key[7..]))
}

pub(super) fn command() -> Result<Command> {
    let git = match crate::artifact::distribution::running().map_err(tool)? {
        Some(bundle) => {
            bundle.member("bin/git").map_err(tool)?;
            bundle.root.join("bin/git")
        }
        None => PathBuf::from("/usr/bin/git"),
    };
    let mut command = Command::new(git);
    command
        .env_clear()
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_ATTR_NOSYSTEM", "1")
        .env("GIT_ALLOW_PROTOCOL", "")
        .args([
            "--no-lazy-fetch",
            "--no-replace-objects",
            "--no-optional-locks",
            "-c",
            "core.hooksPath=/dev/null",
            "-c",
            "core.fsmonitor=false",
        ]);
    Ok(command)
}

pub(super) fn selector(remote: &crate::check::manifest::imports::Remote) -> Result<String> {
    if remote.kind == "hash" {
        return Ok(remote.selector.clone());
    }
    let repo = repository(&remote.fetch)?;
    let name = if remote.kind == "tag" {
        format!("refs/tags/{}", remote.selector)
    } else {
        remote.selector.clone()
    };
    let missing = || {
        Diagnostic::new(
            "E501",
            format!("unavailable selector {name} for {}", remote.fetch),
            remote.span,
        )
    };
    if !repo.join("objects").is_dir() || repo.is_symlink() {
        return Err(missing());
    }
    let lookup = |args: &[&str]| {
        let result = command()?
            .current_dir(&repo)
            .arg("--git-dir=.")
            .args(args)
            .output()
            .map_err(tool)?;
        if result.status.code().is_none() {
            return Err(tool("selector lookup terminated abnormally"));
        }
        let value = std::str::from_utf8(&result.stdout)
            .map_err(|_| tool("invalid Git selector output"))?
            .trim_end();
        if !result.status.success() || !source::revision(value) {
            return Err(missing());
        }
        Ok(value.to_owned())
    };
    let id = lookup(&["show-ref", "--verify", "--hash", "--", &name])?;
    if remote.kind == "tag" {
        lookup(&[
            "rev-parse",
            "--verify",
            "--end-of-options",
            &format!("{id}^{{commit}}"),
        ])
    } else {
        Ok(id)
    }
}

pub(super) fn manifest(revision: &Revision, span: Span) -> Result<super::Manifest> {
    let (input, package) = load(revision, span)?;
    let path = input.path.join("mod.mwy");
    if !path.is_file() {
        return Err(Diagnostic::new(
            "E501",
            format!(
                "{} at {} has no root mod.mwy",
                package.source, package.revision
            ),
            span,
        ));
    }
    let repo = std::rc::Rc::new(super::remote::Repository {
        root: input,
        package: package.clone(),
    });
    let manifest = super::Manifest::remote(path, repo).map_err(|failure| {
        let original = &failure.errors[0];
        Diagnostic::new(
            original.code,
            format!(
                "{} at {} mod.mwy bytes {}..{}: {}",
                package.source,
                package.revision,
                original.span.start,
                original.span.end,
                original.message
            ),
            span,
        )
    })?;
    if manifest.remote_package().as_ref() != Some(&package) {
        return Err(Diagnostic::new(
            "E503",
            "verified package ID differs from the lock",
            span,
        ));
    }
    Ok(manifest)
}

pub(super) fn load(revision: &Revision, span: Span) -> Result<(Scratch, Package)> {
    let result = repository(&revision.source)
        .and_then(|path| Objects::read(&path, |git| tree::Tree::read(git, &revision.commit)));
    let tree = result.map_err(|mut error| {
        error.span = span;
        error.message = format!(
            "{} at {}: {}",
            revision.source, revision.commit, error.message
        );
        error
    })?;
    let digest = tree.digest();
    revision.verify(&digest, span)?;
    let package = Package {
        id: revision.id(),
        source: revision.source.clone(),
        revision: revision.commit.clone(),
        directory: ".".into(),
        digest,
    };
    Ok((tree.stage()?, package))
}

pub(super) struct Objects {
    pub(super) input: ChildStdin,
    pub(super) output: BufReader<ChildStdout>,
    pub(super) remaining: usize,
}

impl Objects {
    pub(super) fn read<T>(repo: &Path, action: impl FnOnce(&mut Self) -> Result<T>) -> Result<T> {
        let objects = repo.join("objects");
        if !objects.is_dir()
            || objects.is_symlink()
            || repo.is_symlink()
            || fs::symlink_metadata(objects.join("info/alternates")).is_ok()
        {
            return Err(unavailable(
                "expected a local, self-contained Git object store",
            ));
        }
        let dir = Scratch::new(&env::temp_dir()).map_err(tool)?;
        let init = command()?
            .current_dir(&dir.path)
            .args([
                "init",
                "--bare",
                "--quiet",
                "--template=",
                "--object-format=sha1",
            ])
            .output()
            .map_err(tool)?;
        if !init.status.success() {
            return Err(tool("cannot create an isolated object reader"));
        }
        let mut child = command()?
            .current_dir(&dir.path)
            .env("GIT_OBJECT_DIRECTORY", objects)
            .args(["cat-file", "--batch"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(tool)?;
        let mut reader = Self {
            input: child.stdin.take().unwrap(),
            output: BufReader::new(child.stdout.take().unwrap()),
            remaining: 256 * 1024 * 1024,
        };
        let result = action(&mut reader);
        drop(reader);
        let status = child.wait().map_err(tool)?;
        if result.is_ok() && !status.success() {
            return Err(tool(format!("abnormal exit: {status}")));
        }
        result
    }

    pub(super) fn root(&mut self, revision: &str) -> Result<String> {
        let commit = self.object(revision, "commit")?;
        let tree = commit
            .split(|b| *b == b'\n')
            .next()
            .and_then(|line| line.strip_prefix(b"tree "))
            .and_then(|id| std::str::from_utf8(id).ok())
            .filter(|id| source::revision(id))
            .ok_or_else(|| unavailable("invalid Git commit tree"))?;
        Ok(tree.into())
    }

    pub(super) fn object(&mut self, id: &str, kind: &str) -> Result<Vec<u8>> {
        if !source::revision(id) {
            return Err(unavailable("expected an exact SHA-1 object ID"));
        }
        writeln!(self.input, "{id}").map_err(tool)?;
        let mut header = String::new();
        self.output
            .by_ref()
            .take(128)
            .read_line(&mut header)
            .map_err(tool)?;
        let size = object_size(&header, id, kind)?;
        self.remaining = self
            .remaining
            .checked_sub(size)
            .ok_or_else(|| Diagnostic::unsupported("Git object byte limit", Span::default()))?;
        let mut data = Vec::new();
        data.try_reserve_exact(size + 1).map_err(tool)?;
        data.resize(size + 1, 0);
        self.output.read_exact(&mut data).map_err(tool)?;
        if data.pop() != Some(b'\n') {
            return Err(tool("invalid Git object terminator"));
        }
        Ok(data)
    }
}

pub(super) fn object_size(header: &str, id: &str, kind: &str) -> Result<usize> {
    if header == format!("{id} missing\n") {
        return Err(unavailable(&format!("missing Git object {id}")));
    }
    let mut fields = header.split_ascii_whitespace();
    if fields.next() != Some(id) || !header.ends_with('\n') {
        return Err(tool("missing or mismatched object header"));
    }
    let actual = fields
        .next()
        .filter(|kind| matches!(*kind, "commit" | "blob" | "tree" | "tag"))
        .ok_or_else(|| tool("invalid object type"))?;
    if actual != kind {
        return Err(unavailable(&format!("expected Git {kind} {id}")));
    }
    fields
        .next()
        .and_then(|v| v.parse::<usize>().ok())
        .filter(|_| fields.next().is_none())
        .ok_or_else(|| tool("invalid object size"))
}

#[cfg(test)]
mod tests;
