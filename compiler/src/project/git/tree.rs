use super::{Objects, unavailable};
use crate::ast::Span;
use crate::check::Result;
use crate::diagnostic::Diagnostic;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

pub(super) const MAX_ENTRIES: usize = 65_536;
pub(super) const MAX_PATH_BYTES: usize = 16 * 1024 * 1024;

pub(in crate::project) struct Tree {
    pub(in crate::project) files: BTreeMap<String, Blob>,
}

pub(in crate::project) struct Blob {
    pub(in crate::project) executable: bool,
    pub(in crate::project) data: Vec<u8>,
}

impl Tree {
    pub(super) fn digest(&self) -> String {
        let mut hash = Sha256::new();
        hash.update(b"meowy-tree-v1\0");
        for (name, item) in &self.files {
            hash.update((name.len() as u32).to_be_bytes());
            hash.update(name.as_bytes());
            hash.update([u8::from(item.executable)]);
            hash.update((item.data.len() as u64).to_be_bytes());
            hash.update(&item.data);
        }
        format!("sha256:{:x}", hash.finalize())
    }

    pub(super) fn read(git: &mut Objects, revision: &str) -> Result<Self> {
        let mut pending = vec![(String::new(), git.root(revision)?)];
        let mut files = BTreeMap::new();
        let mut seen = BTreeSet::new();
        let mut bytes = 0;
        while let Some((prefix, id)) = pending.pop() {
            let tree = git.object(&id, "tree")?;
            let mut rest = tree.as_slice();
            while !rest.is_empty() {
                let (mode, name, key) = entry(&mut rest)?;
                let path = if prefix.is_empty() {
                    name.to_owned()
                } else {
                    format!("{prefix}/{name}")
                };
                bytes += path.len();
                if bytes > MAX_PATH_BYTES || seen.len() >= MAX_ENTRIES {
                    return Err(Diagnostic::unsupported(
                        "Git tree inventory limit",
                        Span::default(),
                    ));
                }
                if !seen.insert(path.clone()) {
                    return Err(unavailable(&format!("duplicate Git tree member {path:?}")));
                }
                match mode {
                    "40000" => pending.push((path, key)),
                    "100644" | "100755" => {
                        let data = git.object(&key, "blob")?;
                        files.insert(
                            path,
                            Blob {
                                executable: mode == "100755",
                                data,
                            },
                        );
                    }
                    _ => {
                        return Err(unavailable(&format!(
                            "unsupported Git mode {mode:?} at {path:?}"
                        )));
                    }
                }
            }
        }
        Ok(Self { files })
    }
}

pub(super) fn entry<'a>(rest: &mut &'a [u8]) -> Result<(&'a str, &'a str, String)> {
    use std::fmt::Write;

    let invalid = || unavailable("malformed Git tree entry");
    let end = rest.iter().position(|b| *b == 0).ok_or_else(invalid)?;
    let header =
        std::str::from_utf8(&rest[..end]).map_err(|_| unavailable("invalid UTF-8 in Git tree"))?;
    let (mode, name) = header.split_once(' ').ok_or_else(invalid)?;
    if mode.len() > 6 || !mode.bytes().all(|digit| digit.is_ascii_digit()) {
        return Err(invalid());
    }
    if matches!(name, "" | "." | ".." | ".git") || name.contains('/') {
        return Err(unavailable("invalid Git tree path component"));
    }
    let (raw, next) = rest[end + 1..].split_at_checked(20).ok_or_else(invalid)?;
    let mut id = String::with_capacity(40);
    for b in raw {
        write!(&mut id, "{b:02x}").unwrap();
    }
    *rest = next;
    Ok((mode, name, id))
}

impl Tree {
    pub(super) fn stage(self) -> Result<super::Scratch> {
        use std::fs;
        use std::io::Write;
        use std::os::unix::fs::PermissionsExt;

        let parent = std::env::temp_dir().canonicalize().map_err(super::tool)?;
        let dir = super::Scratch::new(&parent).map_err(super::tool)?;
        fs::set_permissions(&dir.path, fs::Permissions::from_mode(0o700)).map_err(super::tool)?;
        for (name, blob) in self.files {
            if name
                .split('/')
                .any(|part| matches!(part, "" | "." | ".." | ".git"))
            {
                return Err(unavailable("invalid Git member path"));
            }
            let path = dir.path.join(&name);
            let parent = path.parent().expect("validated tree member");
            fs::create_dir_all(parent).map_err(super::tool)?;
            let mut out = fs::File::create_new(&path).map_err(super::tool)?;
            out.write_all(&blob.data).map_err(super::tool)?;
            let mode = if blob.executable { 0o755 } else { 0o644 };
            out.set_permissions(fs::Permissions::from_mode(mode))
                .map_err(super::tool)?;
        }
        Ok(dir)
    }
}
