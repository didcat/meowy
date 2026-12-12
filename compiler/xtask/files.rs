use super::Result;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

pub(crate) fn copy(src: &Path, dest: &Path) -> Result<()> {
    if !src.is_file() || dest.is_symlink() || dest.try_exists()? {
        return Err(format!("cannot stage {}", dest.display()).into());
    }
    fs::create_dir_all(dest.parent().ok_or("missing destination parent")?)?;
    fs::copy(src, dest)?;
    Ok(())
}

pub(crate) fn platform(name: &str) -> bool {
    matches!(
        name,
        "libc.so.6"
            | "libm.so.6"
            | "libdl.so.2"
            | "libpthread.so.0"
            | "librt.so.1"
            | "ld-linux-x86-64.so.2"
            | "/lib64/ld-linux-x86-64.so.2"
    )
}

pub(crate) fn relocate(root: &Path, name: &str) -> Result<()> {
    let path = root.join("bin").join(name);
    let status = Command::new("/usr/bin/patchelf")
        .args(["--force-rpath", "--set-rpath", "$ORIGIN/../lib"])
        .arg(&path)
        .env_clear()
        .status()?;
    if !status.success() {
        return Err(format!("cannot set relative tool library path for {name}").into());
    }
    let libraries = Command::new("/usr/bin/ldd")
        .arg(&path)
        .env_clear()
        .env("PATH", "/usr/bin")
        .output()?;
    if !libraries.status.success() {
        return Err(format!("cannot inspect libraries of {name}").into());
    }
    for line in String::from_utf8(libraries.stdout)?.lines() {
        let Some((lib, target)) = line.trim().split_once(" => ") else {
            continue;
        };
        if platform(lib) {
            continue;
        }
        let (actual, _) = target
            .rsplit_once(" (0x")
            .ok_or_else(|| format!("missing {lib} for {name}"))?;
        if Path::new(actual).canonicalize()? != root.join("lib").join(lib) {
            return Err(format!("{name} uses an external {lib}").into());
        }
    }
    Ok(())
}

pub(crate) fn inventory(root: &Path) -> Result<Vec<Value>> {
    let mut items = BTreeMap::new();
    let mut pending = vec![root.to_owned()];
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            let kind = entry.file_type()?;
            if kind.is_dir() {
                pending.push(path);
                continue;
            }
            if !kind.is_file() {
                return Err("only regular files are allowed in a distribution".into());
            }
            let name = path
                .strip_prefix(root)?
                .to_str()
                .ok_or("invalid inventory path")?;
            if name == "distribution.json" {
                continue;
            }
            let mut hash = Sha256::new();
            let bytes = io::copy(&mut fs::File::open(&path)?, &mut hash)?;
            items.insert(
                name.to_owned(),
                json!({
                    "path":name, "bytes":bytes, "digest":format!("sha256:{:x}", hash.finalize())
                }),
            );
        }
    }
    Ok(items.into_values().collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Stage;

    #[test]
    pub(crate) fn inventory_keeps_order_and_exact_bytes_without_following_links() {
        let stage = Stage::new(&std::env::temp_dir()).unwrap();
        let dir = stage.path.as_path();
        let source = dir.join("é");
        fs::write(&source, b"abc").unwrap();
        fs::write(dir.join("distribution.json"), "outside the inventory").unwrap();
        let copy_path = dir.join("other/copy");
        copy(&source, &copy_path).unwrap();
        assert!(copy(&source, &copy_path).is_err());
        fs::write(&source, b"abc\r\n").unwrap();
        let items = inventory(dir).unwrap();
        assert_eq!(items.len(), 2);
        assert_eq!(items[0]["path"], "other/copy");
        assert_eq!(items[0]["bytes"], 3);
        assert_eq!(
            items[0]["digest"],
            "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(items[1]["path"], "é");
        assert_eq!(items[1]["bytes"], 5);
        let link = dir.join("link");
        std::os::unix::fs::symlink("absent", &link).unwrap();
        assert!(inventory(dir).is_err());
        assert!(copy(&source, &link).is_err());
        assert!(!dir.join("absent").exists());
    }

    #[test]
    pub(crate) fn platform_exceptions_do_not_include_tool_or_cpp_libraries() {
        for name in ["libc.so.6", "libm.so.6", "/lib64/ld-linux-x86-64.so.2"] {
            assert!(platform(name));
        }
        for name in [
            "libLLVM.so.23.1",
            "libstdc++.so.6",
            "liblldELF.so.23.1",
            "libc.so.6.extra",
        ] {
            assert!(!platform(name));
        }
    }
}
