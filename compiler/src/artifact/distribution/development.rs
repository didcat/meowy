use super::{Descriptor, Distribution, Member};
use crate::artifact::digest;
use sha2::{Digest, Sha256};
use std::{fs, io, path::Path};

pub(crate) const RELEASE: &str = concat!(env!("CARGO_PKG_VERSION"), "-bootstrap");
pub(crate) const INPUTS: &str = include_str!(concat!(env!("OUT_DIR"), "/host-files"));

impl Member {
    pub(crate) fn read(name: &str, file: &Path) -> Result<Self, String> {
        let mut data = fs::File::open(file).map_err(|err| format!("cannot open {name}: {err}"))?;
        let mut hash = Sha256::new();
        let bytes =
            io::copy(&mut data, &mut hash).map_err(|err| format!("cannot read {name}: {err}"))?;
        Ok(Self {
            path: name.into(),
            bytes,
            digest: format!("sha256:{:x}", hash.finalize()),
        })
    }
}

pub(crate) fn host(exe: &Path) -> Result<Distribution, String> {
    let runtime = crate::backend::RUNTIME_ARCHIVE;
    let mut inventory = vec![
        Member::read("bin/meowy", exe)?,
        Member {
            path: "lib/meowy/runtime.a".into(),
            bytes: runtime.len() as u64,
            digest: digest(runtime),
        },
    ];
    for line in INPUTS.lines() {
        let (name, path) = line.split_once('\t').ok_or("malformed host inputs")?;
        inventory.push(Member::read(name, Path::new(path))?);
    }
    inventory.sort_by(|a, b| a.path.cmp(&b.path));
    let descriptor = Descriptor {
        schema: "meowy.distribution".into(),
        version: 1,
        release: RELEASE.into(),
        target: crate::driver::TARGET.into(),
        cpu_features: vec!["x86-64".into(), "sse2".into()],
        minimum_kernel: env!("MEOWY_HOST_KERNEL").into(),
        minimum_glibc: env!("MEOWY_HOST_GLIBC").into(),
        link_modes: vec!["platform".into()],
        lto_modes: vec!["off".into()],
        debug_modes: vec!["none".into()],
        inventory,
    };
    let mut bytes = serde_json::to_vec(&descriptor).map_err(|err| err.to_string())?;
    bytes.push(b'\n');
    Descriptor::parse(&bytes)?;
    Ok(Distribution {
        version: descriptor.release,
        digest: digest(&bytes),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    pub(super) fn host_inputs_are_sorted_and_include_declared_tool_and_target_files() {
        let mut files = std::collections::BTreeMap::new();
        for line in INPUTS.lines() {
            let (name, path) = line.split_once('\t').unwrap();
            assert!(crate::artifact::member(name));
            assert!(Path::new(path).is_absolute());
            assert!(files.insert(name, path).is_none());
        }
        assert_eq!(files["bin/clang"], env!("MEOWY_CLANG"));
        assert_eq!(files["bin/ld.lld"], env!("MEOWY_LLD"));
        for file in [
            "sysroot/lib/Scrt1.o",
            "sysroot/lib/libc.so.6",
            "sysroot/lib/libgcc.a",
        ] {
            assert!(Path::new(files[file]).is_file());
        }
        assert!(files.keys().any(|name| name.starts_with("lib/libLLVM")));
    }
}
