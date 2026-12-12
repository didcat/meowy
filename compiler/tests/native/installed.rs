use super::{Case, Command, fs};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::io;
use std::path::Path;

pub(crate) fn install(root: &Path) {
    let mut files = BTreeMap::new();
    for line in include_str!(concat!(env!("OUT_DIR"), "/host-files")).lines() {
        let (name, file) = line.split_once('\t').unwrap();
        if name.starts_with("sysroot/") || name == "bin/ld.lld" {
            files.insert(name, file);
        }
    }
    files.insert("bin/meowy", env!("CARGO_BIN_EXE_meowy"));
    files.insert("lib/meowy/runtime.a", env!("MEOWY_RUNTIME_ARCHIVE"));
    let mut inventory = Vec::new();
    for (name, file) in files {
        let path = root.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::copy(file, &path).unwrap();
        let mut hash = Sha256::new();
        let bytes = io::copy(&mut fs::File::open(path).unwrap(), &mut hash).unwrap();
        inventory.push(
            json!({"path":name,"bytes":bytes,"digest":format!("sha256:{:x}", hash.finalize())}),
        );
    }
    let descriptor = json!({
        "schema":"meowy.distribution","version":1, "release":concat!(env!("CARGO_PKG_VERSION"),"-bootstrap"),
        "target":meowy::driver::TARGET, "cpu_features":["x86-64","sse2"],
        "minimum_kernel":env!("MEOWY_HOST_KERNEL"),"minimum_glibc":env!("MEOWY_HOST_GLIBC"),
        "link_modes":["platform"],"lto_modes":["off"],"debug_modes":["none"],"inventory":inventory
    });
    fs::write(root.join("distribution.json"), format!("{descriptor}\n")).unwrap();
}

#[test]
pub(crate) fn installed_compiler_uses_only_the_verified_target_inputs_after_relocation() {
    let case = Case::new(r#"@"debug".print("linked");->13"#);
    let root = case.path.join("relocated tools");
    let original = case.path.join("original");
    install(&original);
    fs::rename(original, &root).unwrap();
    let invoke = |args: &[&str]| {
        Command::new(root.join("bin/meowy"))
            .current_dir(&case.path)
            .env_clear()
            .env("PATH", "")
            .env("CC", "missing")
            .env("LIBRARY_PATH", "missing")
            .env("LDFLAGS", "-lmissing")
            .args(args)
            .output()
            .unwrap()
    };
    let result = invoke(&["--version"]);
    let descriptor = root.join("distribution.json");
    let digest = format!(
        "sha256:{:x}",
        Sha256::digest(fs::read(&descriptor).unwrap())
    );
    assert!(String::from_utf8(result.stdout).unwrap().contains(&digest));
    for profile in ["debug", "release"] {
        let ran = invoke(&["run", "main.mwy", "--profile", profile]);
        assert_eq!(ran.status.code(), Some(13), "{ran:?}");
        assert_eq!(ran.stdout, b"linked\n");
    }
    fs::hard_link(root.join("sysroot/lib/crti.o"), case.path.join("copy")).unwrap();
    for name in ["copy", "relocated tools/distribution.json"] {
        assert_eq!(
            invoke(&["build", "main.mwy", "--output", name])
                .status
                .code(),
            Some(2)
        );
    }
    fs::write(root.join("sysroot/lib/crti.o"), b"changed").unwrap();
    for action in ["check", "build", "run"] {
        let rejected = invoke(&[action, "main.mwy", "--json"]);
        assert!(rejected.stdout.is_empty());
        assert_eq!(rejected.status.code(), Some(1));
        assert!(String::from_utf8(rejected.stderr).unwrap().contains("E507"));
    }
    fs::rename(&descriptor, root.join("saved.json")).unwrap();
    let missing = invoke(&["run", "main.mwy", "--json"]);
    assert!(missing.stdout.is_empty());
    assert_eq!(missing.status.code(), Some(1));
    assert!(
        String::from_utf8(missing.stderr)
            .unwrap()
            .contains("missing distribution.json")
    );
}
