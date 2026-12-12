use super::{Lock, Package};
use crate::artifact::{digest_text, member};
use crate::check::manifest::source;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

pub(crate) fn package_id(url: &str, revision: &str, directory: &str) -> String {
    let mut hash = Sha256::new();
    hash.update(url);
    hash.update([0]);
    hash.update(revision);
    hash.update([0]);
    hash.update(directory);
    format!("git:{:x}", hash.finalize())
}

pub(super) fn alias(value: &str) -> bool {
    value
        .as_bytes()
        .first()
        .is_some_and(|c| !c.is_ascii_digit())
        && value
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'_')
}

pub(super) fn local(value: &str) -> bool {
    let Some(mut path) = value.strip_prefix("local:") else {
        return false;
    };
    if path == "." {
        return true;
    }
    while let Some(rest) = path.strip_prefix("../") {
        path = rest;
    }
    path == ".." || member(path)
}

impl Package {
    pub(super) fn validate(&self, index: usize) -> Result<(), String> {
        let key = format!("packages[{index}]");
        if source::fetch(&self.source).as_ref() != Some(&self.source) {
            return Err(format!("{key}.source is not a canonical Git HTTPS source"));
        }
        if !source::revision(&self.revision) {
            return Err(format!("invalid {key}.revision"));
        }
        if self.directory != "." && !member(&self.directory) {
            return Err(format!("invalid {key}.directory"));
        }
        if !digest_text(&self.digest) {
            return Err(format!("invalid {key}.digest"));
        }
        let expected = package_id(&self.source, &self.revision, &self.directory);
        if self.id != expected {
            return Err(format!("invalid {key}.id, expected {expected}"));
        }
        Ok(())
    }
}

impl Lock {
    pub(crate) fn validate(&self) -> Result<(), String> {
        if self.distribution.version.is_empty() || !digest_text(&self.distribution.digest) {
            return Err("invalid distribution version or digest".into());
        }
        let mut packages = BTreeMap::new();
        let mut digests = BTreeMap::new();
        for (index, package) in self.packages.iter().enumerate() {
            package.validate(index)?;
            if packages
                .last_key_value()
                .is_some_and(|(id, _)| *id >= package.id.as_str())
            {
                return Err(format!("packages[{index}].id repeats or is out of order"));
            }
            let identity = (&package.source, &package.revision);
            if digests
                .insert(identity, &package.digest)
                .is_some_and(|old| old != &package.digest)
            {
                return Err(format!(
                    "packages[{index}].digest disagrees with the same source and revision"
                ));
            }
            packages.insert(package.id.as_str(), package);
        }
        let mut previous = None;
        for (index, request) in self.requests.iter().enumerate() {
            let key = format!("requests[{index}]");
            let identity = (&request.from, &request.alias);
            if previous.is_some_and(|old| old >= identity) {
                return Err(format!("{key} repeats or is out of order"));
            }
            previous = Some(identity);
            if !alias(&request.alias) {
                return Err(format!("invalid {key}.alias"));
            }
            if !local(&request.from) && !packages.contains_key(request.from.as_str()) {
                return Err(format!("unknown {key}.from"));
            }
            let package = packages
                .get(request.package.as_str())
                .ok_or_else(|| format!("missing {key}.package"))?;
            if package.source != request.fetch || package.directory != "." {
                return Err(format!(
                    "{key}.package must select its fetch source at the repository root"
                ));
            }
            let selector = &request.selector;
            if source::selector(&selector.kind, &selector.value).as_ref() != Some(&selector.value) {
                return Err(format!("invalid or noncanonical {key}.selector"));
            }
            if selector.kind == "hash" && selector.value != package.revision {
                return Err(format!(
                    "{key}.selector does not match the selected revision"
                ));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::artifact::lock::tests::EXAMPLE;

    #[test]
    pub(super) fn derives_package_ids_and_checks_normalized_request_origins() {
        let mut lock = Lock::parse(EXAMPLE.as_bytes()).unwrap();
        let package = &lock.packages[0];
        assert_eq!(
            package_id(&package.source, &package.revision, "."),
            package.id
        );
        let mut second = package.clone();
        second.directory = "sub/pkg".into();
        second.id = package_id(&second.source, &second.revision, &second.directory);
        assert_ne!(second.id, package.id);
        lock.requests[0].from = second.id.clone();
        lock.packages.push(second);
        lock.packages.sort_by(|a, b| a.id.cmp(&b.id));
        lock.validate().unwrap();
        lock.packages[0].digest = format!("sha256:{}", "f".repeat(64));
        assert!(lock.validate().unwrap_err().contains("digest"));
        for valid in [
            "local:.",
            "local:..",
            "local:../lib",
            "local:../../src/a",
            "local:a",
        ] {
            assert!(local(valid), "{valid}");
        }
        for invalid in [
            "",
            "local:",
            "local:/x",
            "local:x/../y",
            "local:..//a",
            "local:./x",
            "local:../.",
            "local:../",
        ] {
            assert!(!local(invalid), "{invalid}");
        }
    }

    #[test]
    pub(super) fn malformed_lock_fields_cannot_authorize_a_selection() {
        let example: serde_json::Value = serde_json::from_str(EXAMPLE).unwrap();
        for (pointer, value) in [
            ("/distribution/version", ""),
            ("/distribution/digest", "sha256:abc"),
            ("/packages/0/id", "git:abc"),
            ("/packages/0/revision", "ab"),
            ("/packages/0/directory", "../path"),
            ("/packages/0/directory", "x//y"),
            ("/packages/0/directory", "dir/"),
            ("/packages/0/digest", "sha256:ABC"),
            ("/packages/0/source", "https://example.com:443/geometry.git"),
            ("/requests/0/from", "git:missing"),
            ("/requests/0/alias", "1alias"),
            ("/requests/0/fetch", "https://example.com/different.git"),
            ("/requests/0/package", "git:missing"),
            ("/requests/0/selector/kind", "branch"),
            (
                "/requests/0/selector/value",
                "0123456789abcdef0123456789abcdef01234568",
            ),
        ] {
            let mut input = example.clone();
            *input.pointer_mut(pointer).unwrap() = value.into();
            let error = Lock::parse(&serde_json::to_vec(&input).unwrap()).unwrap_err();
            assert!(
                error.contains(pointer.split('/').nth(1).unwrap()),
                "{pointer}: {error}"
            );
        }
    }

    #[test]
    pub(super) fn rejects_duplicate_keys_unsorted_records_and_unqualified_refs() {
        let mut lock = Lock::parse(EXAMPLE.as_bytes()).unwrap();
        lock.packages.push(lock.packages[0].clone());
        assert!(lock.validate().is_err());
        lock.packages.pop();
        lock.requests.push(lock.requests[0].clone());
        assert!(lock.validate().is_err());
        lock.requests[1].alias = "alpha".into();
        assert!(lock.validate().is_err());
        lock.requests.reverse();
        lock.validate().unwrap();
        lock.requests[0].selector.kind = "ref".into();
        lock.requests[0].selector.value = "main".into();
        assert!(lock.validate().is_err());
        lock.requests[0].selector.value = "refs/heads/main".into();
        lock.validate().unwrap();
    }
}
