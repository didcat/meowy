mod development;

use super::lock::Distribution;
use super::{digest, digest_text, member, record};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::{self, Read};
use std::path::Path;

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Descriptor {
    pub(crate) schema: String,
    pub(crate) version: u32,
    pub(crate) release: String,
    pub(crate) target: String,
    pub(crate) cpu_features: Vec<String>,
    pub(crate) minimum_kernel: String,
    pub(crate) minimum_glibc: String,
    pub(crate) link_modes: Vec<String>,
    pub(crate) lto_modes: Vec<String>,
    pub(crate) debug_modes: Vec<String>,
    #[serde(deserialize_with = "record::many")]
    pub(crate) inventory: Vec<Member>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Member {
    pub(crate) path: String,
    pub(crate) bytes: u64,
    pub(crate) digest: String,
}

impl Descriptor {
    pub(crate) fn parse(bytes: &[u8]) -> Result<Self, String> {
        let record::Record(input) = serde_json::from_slice::<record::Record<Self>>(bytes)
            .map_err(|err| format!("invalid distribution.json: {err}"))?;
        if input.schema != "meowy.distribution" || input.version != 1 {
            return Err("expected meowy.distribution schema 1".into());
        }
        if input.release.is_empty()
            || input.minimum_kernel.is_empty()
            || input.minimum_glibc.is_empty()
            || input.target != crate::driver::TARGET
            || input.cpu_features.iter().any(String::is_empty)
        {
            return Err("invalid distribution identity or target profile".into());
        }
        for (field, modes, accepted) in [
            (
                "link_modes",
                &input.link_modes,
                ["platform", "shared", "static"],
            ),
            ("lto_modes", &input.lto_modes, ["off", "thin", "full"]),
            (
                "debug_modes",
                &input.debug_modes,
                ["embedded", "separate", "none"],
            ),
        ] {
            if !modes.iter().all(|mode| accepted.contains(&mode.as_str())) {
                return Err(format!("invalid distribution {field}"));
            }
        }
        let mut previous = None;
        for (index, item) in input.inventory.iter().enumerate() {
            if !member(&item.path)
                || item.path == "distribution.json"
                || previous.is_some_and(|old| old >= item.path.as_str())
                || item.bytes > (1 << 53) - 1
                || !digest_text(&item.digest)
            {
                return Err(format!("invalid distribution inventory[{index}]"));
            }
            previous = Some(item.path.as_str());
        }
        Ok(input)
    }

    pub(crate) fn verify(&self, root: &Path) -> Result<(), String> {
        if !self.inventory.iter().any(|file| file.path == "bin/meowy") {
            return Err("distribution inventory is missing bin/meowy".into());
        }
        for item in &self.inventory {
            item.verify(root)
                .map_err(|err| format!("distribution member {}: {err}", item.path))?;
        }
        Ok(())
    }
}

impl Member {
    pub(crate) fn verify(&self, root: &Path) -> Result<(), String> {
        let mut path = root.to_owned();
        for part in self.path.split('/') {
            path.push(part);
            let meta = fs::symlink_metadata(&path).map_err(|err| err.to_string())?;
            if meta.is_symlink() {
                return Err("symlink in inventory path".into());
            }
        }
        if !path.is_file() {
            return Err("expected a regular file".into());
        }
        let file = fs::File::open(path).map_err(|err| err.to_string())?;
        let mut hash = Sha256::new();
        let size =
            io::copy(&mut file.take(self.bytes + 1), &mut hash).map_err(|err| err.to_string())?;
        if size != self.bytes {
            return Err(format!("expected {} bytes, read {size}", self.bytes));
        }
        let value = format!("sha256:{:x}", hash.finalize());
        if value != self.digest {
            return Err(format!("expected {}, found {value}", self.digest));
        }
        Ok(())
    }
}

pub(crate) fn current() -> Result<Distribution, String> {
    let exe = std::env::current_exe().map_err(|err| err.to_string())?;
    if let Some(distribution) = installed(&exe)? {
        return Ok(distribution);
    }
    development::host(&exe)
}

pub(crate) fn installed(exe: &Path) -> Result<Option<Distribution>, String> {
    let Some(root) = exe.parent().and_then(Path::parent) else {
        return Ok(None);
    };
    if exe != root.join("bin/meowy") {
        return Ok(None);
    }
    let path = root.join("distribution.json");
    let meta = match fs::symlink_metadata(&path) {
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(err.to_string()),
        Ok(meta) => meta,
    };
    if !meta.is_file() || meta.len() > crate::modules::MAX_BYTES as u64 {
        return Err("invalid distribution.json file or size".into());
    }
    let bytes = fs::read(&path).map_err(|err| err.to_string())?;
    let descriptor = Descriptor::parse(&bytes)?;
    descriptor.verify(root)?;
    Ok(Some(Distribution {
        version: descriptor.release,
        digest: digest(&bytes),
    }))
}

#[cfg(test)]
mod tests;
