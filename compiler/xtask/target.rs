use crate::{Result, files};
use std::collections::BTreeSet;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub(crate) fn stage(root: &Path) -> Result<()> {
    let major = env!("MEOWY_LLVM_VERSION").split('.').next().unwrap();
    let resource = format!("lib/clang/{major}");
    let include = format!("/usr/{resource}/include");
    let inventory = Command::new("/usr/bin/pacman")
        .args([
            "-Ql",
            "glibc",
            "linux-api-headers",
            "clang-libs",
            "clang",
            "compiler-rt",
        ])
        .env_clear()
        .output()?;
    if !inventory.status.success() {
        return Err("cannot identify host development headers".into());
    }
    let paths = String::from_utf8(inventory.stdout)?;
    let mut copied = BTreeSet::new();
    for line in paths.lines() {
        let (package, name) = line.split_once(' ').ok_or("invalid header inventory")?;
        let src = Path::new(name);
        let Some(dest) = header(package, src, &include) else {
            continue;
        };
        if !name.ends_with('/') && copied.insert(dest.clone()) {
            files::copy(src, &root.join(dest))?;
        }
    }
    for name in [
        "crt1.o",
        "crtbeginT.o",
        "crtend.o",
        "libc.a",
        "libpthread.a",
        "libgcc_eh.a",
        "libm.so.6",
    ] {
        let src = compiler_file(name)?;
        files::copy(&src, &root.join("sysroot/lib").join(name))?;
    }
    let builtins = "lib/linux/libclang_rt.builtins-x86_64.a";
    files::copy(
        &Path::new("/usr").join(&resource).join(builtins),
        &root.join(&resource).join(builtins),
    )?;
    probe(root, &resource)
}

pub(crate) fn header(package: &str, source: &Path, resource: &str) -> Option<PathBuf> {
    if matches!(package, "glibc" | "linux-api-headers") {
        return Some(
            Path::new("sysroot/usr/include").join(source.strip_prefix("/usr/include").ok()?),
        );
    }
    if source.starts_with(resource) {
        return Some(source.strip_prefix("/usr").ok()?.to_owned());
    }
    None
}

pub(crate) fn compiler_file(name: &str) -> Result<PathBuf> {
    let output = Command::new(env!("MEOWY_CLANG"))
        .arg(format!("--target={}", meowy::driver::TARGET))
        .arg(format!("-print-file-name={name}"))
        .env_clear()
        .output()?;
    let text = String::from_utf8(output.stdout)?;
    let path = Path::new(text.trim());
    if !output.status.success() || !path.is_absolute() || !path.is_file() {
        return Err(format!("cannot select host target input {name}").into());
    }
    Ok(path.to_owned())
}

pub(crate) fn probe(root: &Path, resource: &str) -> Result<()> {
    let mut child = Command::new(root.join("bin/clang"))
        .env_clear()
        .arg(format!("--target={}", meowy::driver::TARGET))
        .args([
            "-fsyntax-only",
            "-std=c11",
            "-march=x86-64",
            "-nostdinc",
            "-Werror",
        ])
        .arg("-isystem")
        .arg(root.join(resource).join("include"))
        .arg("-isystem")
        .arg(root.join("sysroot/usr/include"))
        .args(["-x", "c", "-"])
        .stdin(Stdio::piped())
        .spawn()?;
    let written = child.stdin.take().unwrap().write_all(
        br#"#include <stdint.h>
#include <limits.h>
#include <pthread.h>
#include <sys/epoll.h>
_Static_assert(sizeof(intptr_t) == 8 && CHAR_BIT == 8 && CHAR_MIN < 0, "target mismatch");
_Static_assert(sizeof(long) == 8 && sizeof(int) == 4, "LP64 required");
"#,
    );
    let status = child.wait()?;
    written?;
    if !status.success() {
        return Err("bundle target header probe failed".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    pub(crate) fn target_and_compiler_headers_use_separate_inventory_roots() {
        let resource = "/usr/lib/clang/23/include";
        for (package, path, dest) in [
            (
                "glibc",
                "/usr/include/stdio.h",
                "sysroot/usr/include/stdio.h",
            ),
            (
                "linux-api-headers",
                "/usr/include/linux/ioctl.h",
                "sysroot/usr/include/linux/ioctl.h",
            ),
            (
                "clang-libs",
                "/usr/lib/clang/23/include/stdint.h",
                "lib/clang/23/include/stdint.h",
            ),
        ] {
            assert_eq!(
                header(package, Path::new(path), resource),
                Some(dest.into())
            );
        }
        assert_eq!(
            header(
                "clang",
                Path::new("/usr/include/clang/AST/Stmt.h"),
                resource
            ),
            None
        );
        assert_eq!(
            header("glibc", Path::new("/usr/lib/libc.so"), resource),
            None
        );
    }
}
