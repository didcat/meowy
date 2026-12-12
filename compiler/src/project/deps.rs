use super::packages::Builder;
use super::selection::{Revision, Select};
use super::{Manifest, Packages};
use crate::artifact::{self, lock::Lock};
use crate::ast::Span;
use crate::check::manifest::imports::Remote;
use crate::diagnostic::Diagnostic;
use crate::driver::Scratch;
use crate::modules::{Failure, Graph, MAX_BYTES};
use std::collections::BTreeSet;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Change<'a> {
    Resolve,
    All,
    Named(&'a str),
}

pub(super) struct Resolve<'a> {
    pub(super) change: Change<'a>,
    pub(super) previous: Option<&'a Lock>,
}

impl Select for Resolve<'_> {
    fn last(&self, name: &str) -> bool {
        self.change == Change::Named(name)
    }

    fn select(
        &self,
        root: &str,
        origin: &str,
        name: &str,
        remote: &Remote,
    ) -> Result<Revision, Diagnostic> {
        match self.change {
            Change::Resolve => {
                if let Some(old) = self.previous
                    && old.request(origin, name).is_some()
                {
                    return old.select(root, origin, name, remote);
                }
            }
            Change::Named(selected) if selected != root => {
                let Some(old) = self.previous else {
                    return Err(Diagnostic::new(
                        "E503",
                        format!("no lock to retain {root}, resolve dependencies first"),
                        remote.span,
                    ));
                };
                return old.select(root, origin, name, remote).map_err(|mut err| {
                    err.message.push_str(&format!(
                        ". Also update root alias {root:?} or update all dependencies"
                    ));
                    err
                });
            }
            _ => {}
        }
        let commit = super::git::selector(remote)?;
        let mut revision = Revision {
            source: remote.fetch.clone(),
            commit,
            expected: None,
        };
        if let Some(package) = self.previous.and_then(|old| old.package(&revision.id())) {
            revision.expected = Some(package.digest.clone());
        }
        Ok(revision)
    }
}

pub(crate) fn resolve(path: PathBuf, change: Change<'_>) -> Result<Vec<String>, Failure> {
    let root = Manifest::load(path)?;
    if let Change::Named(name) = change
        && !root.imports.remotes.contains_key(name)
    {
        let span = root
            .imports
            .locals
            .get(name)
            .or_else(|| root.imports.aliases.get(name))
            .map_or(Span::default(), |dir| dir.span);
        return Err(root.failure(Diagnostic::new(
            "E505",
            format!("{name:?} is not a root remote dependency"),
            span,
        )));
    }
    let path = root.root().join("mod.lock");
    let failed = |message: String| failure(&path, "B002", message);
    let guard = fs::File::open(root.root()).map_err(|err| failed(err.to_string()))?;
    guard
        .try_lock()
        .map_err(|err| failed(format!("cannot lock project directory: {err}")))?;
    let original = Lock::load(&path)?;
    let previous = original.as_ref().map(|file| &file.lock);
    let current = artifact::distribution::current().map_err(|err| failure(&path, "E507", err))?;
    if change != Change::All
        && let Some(lock) = previous
        && lock.distribution != current
    {
        return Err(failure(
            &path,
            "E507",
            format!(
                "locked distribution {} {} differs from {} {}",
                lock.distribution.version,
                lock.distribution.digest,
                current.version,
                current.digest
            ),
        ));
    }
    let mut builder = Builder::default();
    builder.visit(root)?;
    builder.expand(0, &Resolve { previous, change }, &mut BTreeSet::new(), None)?;
    let inputs = Graph::facades(&builder.packages)?;
    let next = builder.packages.records(current)?;
    let mut bytes = serde_json::to_vec_pretty(&next).map_err(|err| failed(err.to_string()))?;
    bytes.push(b'\n');
    if bytes.len() > MAX_BYTES {
        return Err(failure(
            &path,
            "B001",
            "lockfile byte limit exceeded".into(),
        ));
    }
    Lock::parse(&bytes).map_err(failed)?;
    let before = original.as_ref().map(|file| file.source.as_bytes());
    let mut changes = differences(previous, &next);
    write(&path, &builder.packages, &inputs, before, &bytes)?;
    if changes.is_empty() {
        changes.push("verified mod.lock".into());
    }
    Ok(changes)
}

pub(super) fn write(
    path: &Path,
    graph: &Packages,
    inputs: &Graph,
    before: Option<&[u8]>,
    bytes: &[u8],
) -> Result<(), Failure> {
    let failed =
        |err: std::io::Error| failure(path, "B002", format!("cannot stage mod.lock: {err}"));
    let temp = Scratch::new(graph.root_manifest().root()).map_err(failed)?;
    let staged = temp.path.join("mod.lock");
    let mut output = fs::File::create_new(&staged).map_err(failed)?;
    output.write_all(bytes).map_err(failed)?;
    output.sync_all().map_err(failed)?;
    drop(output);
    inputs.verify(&graph.manifests)?;
    let observed = Lock::load(path)?;
    if observed.as_ref().map(|file| file.source.as_bytes()) != before {
        return Err(failure(
            path,
            "E503",
            "mod.lock changed during resolution".into(),
        ));
    }
    if before.is_none() {
        fs::hard_link(staged, path).map_err(failed)?;
    } else if before != Some(bytes) {
        fs::rename(staged, path).map_err(failed)?;
    }
    Ok(())
}

pub(super) fn differences(before: Option<&Lock>, next: &Lock) -> Vec<String> {
    let mut changes = Vec::new();
    if before.is_none_or(|old| old.distribution != next.distribution) {
        if let Some(old) = before {
            changes.push(format!(
                "previous distribution {} {}",
                old.distribution.version, old.distribution.digest
            ));
        }
        changes.push(format!(
            "distribution {} {}",
            next.distribution.version, next.distribution.digest
        ));
    }
    for (prefix, from, to) in [
        ("remove", before, Some(next)),
        ("select", Some(next), before),
    ] {
        if let Some(lock) = from {
            for request in &lock.requests {
                if to.and_then(|other| other.request(&request.from, &request.alias))
                    == Some(request)
                {
                    continue;
                }
                let target = lock.package(&request.package).expect("validated package");
                changes.push(format!(
                    "{prefix} {} {} {} {} {}",
                    request.from, request.alias, target.source, target.revision, target.digest
                ));
            }
        }
    }
    changes
}

pub(super) fn failure(path: &Path, code: &'static str, message: String) -> Failure {
    Failure {
        path: path.to_owned(),
        source: String::new(),
        errors: vec![Diagnostic::new(code, message, Span::default())],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    pub(super) fn publication_rechecks_sources_and_exact_lock_bytes_before_replacing_anything() {
        let dir = Scratch::new(&std::env::temp_dir()).unwrap();
        let root = dir.path.join("mod.mwy");
        let module = dir.path.join("api.mwy");
        let path = dir.path.join("mod.lock");
        let manifest = r#"->export:{->api:@"./api.mwy"}"#;
        let old = include_bytes!("../../../docs/schemas/examples/mod.lock");
        let other = [old.as_slice(), b"\n"].concat();
        fs::write(&root, manifest).unwrap();
        fs::write(&module, "->n:1").unwrap();

        let mut builder = Builder::default();
        builder
            .visit(Manifest::load(root.clone()).unwrap())
            .unwrap();
        let packages = builder.packages;
        let inputs = Graph::facades(&packages).unwrap();
        let publish =
            |before: Option<&[u8]>| write(&path, &packages, &inputs, before, old).unwrap_err();
        fs::write(&path, &other).unwrap();
        for expected in [None, Some(old.as_slice())] {
            let err = publish(expected);
            assert_eq!(err.errors[0].code, "E503");
            assert_eq!(fs::read(&path).unwrap(), other);
        }

        for (file, body) in [(&module, "->n:1"), (&root, manifest)] {
            fs::write(file, format!("{body}\n")).unwrap();
            let err = publish(Some(&other));
            assert_eq!(err.errors[0].code, "E501");
            assert_eq!(&err.path, file);
            assert_eq!(fs::read(&path).unwrap(), other);
            fs::write(file, body).unwrap();
        }
        write(&path, &packages, &inputs, Some(&other), old).unwrap();
        assert_eq!(fs::read(&path).unwrap(), old);
        assert_eq!(fs::read_dir(&dir.path).unwrap().count(), 3);
    }
}
