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
