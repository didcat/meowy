use std::fs;
use std::path::Path;
use std::process::Command;

pub(super) fn host(object: &Path, runtime: &Path, binary: &Path) -> Result<Command, String> {
    fs::write(runtime, crate::backend::RUNTIME_ARCHIVE)
        .map_err(|err| format!("cannot write runtime: {err}"))?;
    let mut command = Command::new(env!("MEOWY_CLANG"));
    command
        .arg(format!("--ld-path={}", env!("MEOWY_LLD")))
        .args([
            "--target=x86_64-unknown-linux-gnu",
            "-march=x86-64",
            "-fPIE",
            "-pie",
            "-Wl,--gc-sections",
            "-Wl,--build-id=sha1",
        ])
        .arg(object)
        .arg(runtime)
        .arg("-o")
        .arg(binary);
    for name in [
        "CC",
        "CXX",
        "CFLAGS",
        "CXXFLAGS",
        "CPPFLAGS",
        "LDFLAGS",
        "LIBRARY_PATH",
        "COMPILER_PATH",
        "GCC_EXEC_PREFIX",
        "CPATH",
        "C_INCLUDE_PATH",
        "CPLUS_INCLUDE_PATH",
    ] {
        command.env_remove(name);
    }
    Ok(command)
}

pub(super) const START: &[&str] = &["Scrt1.o", "crti.o", "crtbeginS.o"];
pub(super) const GROUP: &[&str] = &[
    "libgcc.a",
    "libgcc_s.so.1",
    "libc.so.6",
    "libc_nonshared.a",
    "ld-linux-x86-64.so.2",
];
pub(super) const END: &[&str] = &["crtendS.o", "crtn.o"];

pub(super) fn check() -> Result<(), String> {
    let Some(bundle) = crate::artifact::distribution::running()? else {
        return Ok(());
    };
    let profile = &bundle.descriptor;
    if !profile.cpu_features.iter().any(|s| s == "x86-64")
        || !profile.cpu_features.iter().any(|s| s == "sse2")
        || profile
            .cpu_features
            .iter()
            .any(|s| !matches!(s.as_str(), "x86-64" | "sse2"))
        || !profile.link_modes.iter().any(|s| s == "platform")
        || !profile.lto_modes.iter().any(|s| s == "off")
    {
        return Err("distribution does not supply the baseline platform link profile".into());
    }
    bundle.member("bin/ld.lld")?;
    let runtime = bundle.member("lib/meowy/runtime.a")?;
    if runtime.digest != crate::artifact::digest(crate::backend::RUNTIME_ARCHIVE) {
        return Err("distribution runtime differs from the compiler runtime".into());
    }
    for name in START.iter().chain(GROUP).chain(END) {
        bundle.member(&format!("sysroot/lib/{name}"))?;
    }
    Ok(())
}

pub(super) fn command(object: &Path, runtime: &Path, binary: &Path) -> Result<Command, String> {
    let Some(bundle) = crate::artifact::distribution::running()? else {
        return host(object, runtime, binary);
    };
    let sysroot = bundle.root.join("sysroot/lib");
    let mut command = Command::new(bundle.root.join("bin/ld.lld"));
    command.env_clear().args([
        "-m",
        "elf_x86_64",
        "-pie",
        "--dynamic-linker",
        "/lib64/ld-linux-x86-64.so.2",
        "--eh-frame-hdr",
        "--hash-style=gnu",
        "--gc-sections",
        "--build-id=sha1",
        "--threads=1",
    ]);
    command.args(START.iter().map(|name| sysroot.join(name)));
    command
        .arg(object)
        .arg(bundle.root.join("lib/meowy/runtime.a"));
    command.arg("--start-group");
    for name in GROUP {
        let optional = matches!(*name, "libgcc_s.so.1" | "ld-linux-x86-64.so.2");
        if optional {
            command.arg("--as-needed");
        }
        command.arg(sysroot.join(name));
        if optional {
            command.arg("--no-as-needed");
        }
    }
    command
        .arg("--end-group")
        .args(END.iter().map(|name| sysroot.join(name)));
    command.arg("-o").arg(binary);
    Ok(command)
}

pub(super) fn protect(path: &Path) -> Result<(), String> {
    let Some(bundle) = crate::artifact::distribution::running()? else {
        return Ok(());
    };
    super::protect(path, &bundle.root.join("distribution.json"))?;
    if path.try_exists().map_err(|err| err.to_string())? {
        for input in &bundle.descriptor.inventory {
            super::protect(path, &bundle.root.join(&input.path))?;
        }
    }
    Ok(())
}
