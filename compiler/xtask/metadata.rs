use crate::{Result, files};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Command;

pub(crate) fn stage(root: &Path) -> Result<()> {
    let compiler = Path::new(env!("CARGO_MANIFEST_DIR"));
    let repo = compiler.parent().ok_or("missing source tree")?;
    let share = root.join("share/meowy");
    let licenses = share.join("licenses");
    files::copy(&repo.join("LICENSE"), &licenses.join("meowy/LICENSE"))?;
    files::copy(&compiler.join("Cargo.lock"), &share.join("Cargo.lock"))?;
    for name in [
        "build-report",
        "capsule",
        "common",
        "diagnostic",
        "distribution",
        "lock",
        "runtime-event",
    ] {
        let file = format!("schemas/{name}.schema.json");
        files::copy(&repo.join("docs").join(&file), &share.join(file))?;
    }
    for name in ["cleanup", "generated", "owned", "strings"] {
        let file = format!("runtime/include/meowy/{name}.hpp");
        files::copy(&repo.join(&file), &share.join(file))?;
    }
    for file in [
        "clang/LICENSE",
        "clang-libs/LICENSE",
        "llvm/LICENSE",
        "llvm-libs/LICENSE",
        "compiler-rt/LICENSE",
        "lld/LICENSE",
        "icu/LICENSE",
        "libedit/COPYING",
        "libffi/LICENSE",
        "libxml2/Copyright",
        "ncurses/COPYING",
        "zstd/LICENSE",
        "zlib/LICENSE",
        "zlib-ng/LICENSE.md",
        "pcre2/BSD-2-Clause.txt",
        "pcre2/BSD-3-Clause.txt",
        "pcre2/PCRE2-exception.txt",
        "libgcc/RUNTIME.LIBRARY.EXCEPTION",
        "libstdc++/RUNTIME.LIBRARY.EXCEPTION",
        "rust/COPYRIGHT-library.html.rustc",
        "spdx/LGPL-2.1-or-later.txt",
        "spdx/GPL-2.0-only.txt",
        "spdx/exceptions/Linux-syscall-note.txt",
        "spdx/GPL-3.0-or-later.txt",
    ] {
        files::copy(
            &Path::new("/usr/share/licenses").join(file),
            &licenses.join(file),
        )?;
    }
    let crates = rust_inputs(compiler, &licenses)?;
    let native = native_inputs()?;
    let metadata = json!({
        "rust":env!("MEOWY_RUST_VERSION"),
        "llvm":env!("MEOWY_LLVM_VERSION"),
        "target":meowy::driver::TARGET,
        "crates":crates,
        "native":native,
    });
    fs::write(share.join("bootstrap.json"), format!("{metadata}\n"))?;
    Ok(())
}

pub(crate) fn native_inputs() -> Result<BTreeMap<String, String>> {
    let packages = Command::new("/usr/bin/pacman")
        .env_clear()
        .args([
            "-Q",
            "clang",
            "clang-libs",
            "compiler-rt",
            "glibc",
            "git",
            "pcre2",
            "zlib-ng",
            "icu",
            "libedit",
            "libffi",
            "libgcc",
            "libstdc++",
            "libxml2",
            "linux-api-headers",
            "lld",
            "llvm",
            "llvm-libs",
            "ncurses",
            "patchelf",
            "zlib",
            "zstd",
        ])
        .output()?;
    if !packages.status.success() {
        return Err("cannot identify the target and build packages".into());
    }
    let mut versions = BTreeMap::new();
    for line in String::from_utf8(packages.stdout)?.lines() {
        let (name, version) = line.split_once(' ').ok_or("invalid package record")?;
        versions.insert(name.into(), version.into());
    }
    Ok(versions)
}

pub(crate) fn rust_inputs(compiler: &Path, licenses: &Path) -> Result<BTreeMap<String, String>> {
    let metadata = Command::new(env!("CARGO"))
        .current_dir(compiler)
        .args([
            "metadata",
            "--offline",
            "--locked",
            "--format-version",
            "1",
            "--filter-platform",
            meowy::driver::TARGET,
        ])
        .output()?;
    if !metadata.status.success() {
        return Err("cannot load offline Cargo package metadata".into());
    }
    let data: Value = serde_json::from_slice(&metadata.stdout)?;
    let mut inputs = BTreeMap::new();
    for package in data["packages"]
        .as_array()
        .ok_or("missing Cargo packages")?
    {
        if package["source"].is_null() {
            continue;
        }
        let name = crate_name(package)?;
        let source = Path::new(
            package["manifest_path"]
                .as_str()
                .ok_or("missing crate manifest")?,
        )
        .parent()
        .ok_or("missing crate directory")?;
        let mut count = 0;
        for entry in fs::read_dir(source)? {
            let entry = entry?;
            let file = entry.file_name();
            let Some(text) = file.to_str() else { continue };
            if entry.file_type()?.is_file()
                && ["LICENSE", "COPYING", "UNLICENSE", "NOTICE"]
                    .iter()
                    .any(|p| text.starts_with(p))
            {
                files::copy(&entry.path(), &licenses.join("rust").join(&name).join(file))?;
                count += 1;
            }
        }
        if count == 0 {
            return Err(format!("missing license files for {name}").into());
        }
        inputs.insert(
            name,
            package["license"]
                .as_str()
                .ok_or("missing crate license")?
                .into(),
        );
    }
    Ok(inputs)
}

pub(crate) fn crate_name(package: &Value) -> Result<String> {
    let name = package["name"].as_str().ok_or("missing crate name")?;
    let version = package["version"].as_str().ok_or("missing crate version")?;
    let key = format!("{name}-{version}");
    if name.is_empty()
        || version.is_empty()
        || !key
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b".-_+".contains(&byte))
    {
        return Err("invalid crate identity".into());
    }
    Ok(key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    pub(crate) fn inventory_uses_only_package_names_and_versions_as_directory_names() {
        let mut package =
            json!({"name":"crypto-common","version":"0.1.7","manifest_path":"ignored"});
        assert_eq!(crate_name(&package).unwrap(), "crypto-common-0.1.7");
        for name in ["", "../escape", "/absolute", "lib\\file"] {
            package["name"] = name.into();
            assert!(crate_name(&package).is_err());
        }
    }
}
