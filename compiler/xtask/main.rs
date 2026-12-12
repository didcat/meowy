mod files;
mod metadata;
mod target;

use serde_json::json;
use sha2::{Digest, Sha256};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

pub(crate) type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub(crate) struct Stage {
    pub(crate) path: PathBuf,
}

impl Stage {
    pub(crate) fn new(parent: &Path) -> Result<Self> {
        fs::create_dir_all(parent)?;
        let path = parent
            .canonicalize()?
            .join(format!(".stage-{}", std::process::id()));
        fs::create_dir(&path)?;
        Ok(Self { path })
    }

    pub(crate) fn assemble(&self) -> Result<PathBuf> {
        let tool = env::current_exe()?.with_file_name("meowy");
        files::copy(&tool, &self.path.join("bin/meowy"))?;
        for line in include_str!(concat!(env!("OUT_DIR"), "/host-files")).lines() {
            let (name, src) = line.split_once('\t').ok_or("invalid host inventory")?;
            if let Some(lib) = name.strip_prefix("lib/")
                && files::platform(lib)
            {
                continue;
            }
            if matches!(name, "sysroot/lib/libc.so" | "sysroot/lib/libgcc_s.so") {
                continue;
            }
            files::copy(Path::new(src), &self.path.join(name))?;
        }
        fs::create_dir_all(self.path.join("lib/meowy"))?;
        fs::write(
            self.path.join("lib/meowy/runtime.a"),
            meowy::backend::RUNTIME_ARCHIVE,
        )?;
        for name in ["meowy", "ld.lld", "clang", "git"] {
            files::relocate(&self.path, name)?;
        }
        target::stage(&self.path)?;
        metadata::stage(&self.path)?;
        let inventory = files::inventory(&self.path)?;
        let descriptor = json!({
            "schema":"meowy.distribution","version":1,
            "release":concat!(env!("CARGO_PKG_VERSION"),"-bootstrap"),
            "target":meowy::driver::TARGET,"cpu_features":["x86-64","sse2"],
            "minimum_kernel":env!("MEOWY_HOST_KERNEL"),"minimum_glibc":env!("MEOWY_HOST_GLIBC"),
            "link_modes":["platform"],"lto_modes":["off"],"debug_modes":["none"],
            "inventory":inventory,
        });
        let bytes = format!("{descriptor}\n").into_bytes();
        fs::write(self.path.join("distribution.json"), &bytes)?;
        let hash = format!("{:x}", Sha256::digest(&bytes));
        let result = Command::new(self.path.join("bin/meowy"))
            .arg("--version")
            .env_clear()
            .output()?;
        if !result.status.success()
            || !String::from_utf8(result.stdout)?.contains(&format!("sha256:{hash}"))
        {
            return Err(format!(
                "compiler rejected the bundle: {}",
                String::from_utf8_lossy(&result.stderr)
            )
            .into());
        }
        let output = self.path.with_file_name(hash);
        if output.try_exists()? {
            if output.is_symlink()
                || files::inventory(&output)? != inventory
                || fs::read(output.join("distribution.json"))? != bytes
            {
                return Err("existing bundle does not match its descriptor".into());
            }
        } else {
            fs::rename(&self.path, &output)?;
        }
        Ok(output)
    }
}

impl Drop for Stage {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

pub(crate) fn run() -> Result<PathBuf> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [action, output] = args.as_slice() else {
        return Err("usage: xtask bundle DIR".into());
    };
    if action != "bundle" || output.is_empty() {
        return Err("usage: xtask bundle DIR".into());
    }
    Stage::new(Path::new(output))?.assemble()
}

pub fn main() -> ExitCode {
    match run() {
        Ok(path) => {
            println!("{}", path.display());
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("xtask: {err}");
            ExitCode::FAILURE
        }
    }
}
