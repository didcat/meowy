use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

pub(crate) const VERSION: &str = "23.1.7";
pub(crate) const CLANG: &str = "/usr/bin/clang";
pub(crate) const CXX: &str = "/usr/bin/clang++";
pub(crate) const LLD: &str = "/usr/bin/ld.lld";
pub(crate) const LLVM: &str = "/usr/bin/llvm-config";
pub(crate) const AR: &str = "/usr/bin/llvm-ar";

pub(crate) fn output(tool: &str, args: &[&str]) -> String {
    let result = Command::new(tool)
        .args(args)
        .output()
        .unwrap_or_else(|error| panic!("cannot run pinned bootstrap tool {tool}: {error}"));
    assert!(
        result.status.success(),
        "{tool} failed: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    String::from_utf8(result.stdout)
        .expect("bootstrap tool output must be UTF-8")
        .trim()
        .to_owned()
}

pub(crate) fn run(tool: &str, args: &[String]) {
    let result = Command::new(tool)
        .args(args)
        .output()
        .unwrap_or_else(|error| panic!("cannot run pinned bootstrap tool {tool}: {error}"));
    assert!(
        result.status.success(),
        "{tool} failed: {}",
        String::from_utf8_lossy(&result.stderr)
    );
}

pub(crate) fn archive(dir: &Path, name: &str, object: &Path) -> PathBuf {
    let path = dir.join(format!("lib{name}.a"));
    run(
        AR,
        &[
            "rcsD".into(),
            path.display().to_string(),
            object.display().to_string(),
        ],
    );
    path
}

pub(crate) fn host_inputs(dir: &Path) {
    let mut files = std::collections::BTreeMap::new();
    for (name, tool) in [("clang", CLANG), ("ld.lld", LLD), ("git", "/usr/bin/git")] {
        files.insert(format!("bin/{name}"), tool.to_owned());
        let result = Command::new("/usr/bin/ldd")
            .arg(tool)
            .env_clear()
            .env("PATH", "/usr/bin")
            .output()
            .expect("inspect the host tool libraries");
        assert!(result.status.success(), "cannot inspect {tool}");
        let text = String::from_utf8(result.stdout).expect("host library paths must be UTF-8");
        for line in text.lines() {
            let Some((lib, path)) = line.split_once(" => ") else {
                continue;
            };
            let path = path.split_whitespace().next().unwrap();
            assert!(
                Path::new(path).is_absolute(),
                "unresolved host library {lib}"
            );
            let name = Path::new(lib.trim())
                .file_name()
                .and_then(|s| s.to_str())
                .expect("host library name");
            if let Some(previous) = files.insert(format!("lib/{name}"), path.to_owned()) {
                assert_eq!(previous, path, "conflicting host libraries for {name}");
            }
        }
    }
    for name in [
        "Scrt1.o",
        "crti.o",
        "crtbeginS.o",
        "crtendS.o",
        "crtn.o",
        "libc.so",
        "libc.so.6",
        "libc_nonshared.a",
        "libgcc.a",
        "libgcc_s.so",
        "libgcc_s.so.1",
        "ld-linux-x86-64.so.2",
    ] {
        let path = output(
            CLANG,
            &[
                "--target=x86_64-unknown-linux-gnu",
                &format!("-print-file-name={name}"),
            ],
        );
        let path = path.trim();
        assert!(
            Path::new(path).is_absolute() && Path::new(path).is_file(),
            "missing {name}"
        );
        files.insert(format!("sysroot/lib/{name}"), path.to_owned());
    }
    let mut paths = String::new();
    for (name, path) in files {
        println!("cargo:rerun-if-changed={path}");
        paths.push_str(&format!("{name}\t{path}\n"));
    }
    std::fs::write(dir.join("host-files"), paths).expect("record bootstrap inputs");
    let kernel = output("/usr/bin/uname", &["-r"]);
    let release = kernel
        .trim()
        .split('.')
        .take(2)
        .collect::<Vec<_>>()
        .join(".");
    let libc = output("/usr/bin/getconf", &["GNU_LIBC_VERSION"]);
    println!("cargo:rustc-env=MEOWY_HOST_KERNEL={release}");
    println!(
        "cargo:rustc-env=MEOWY_HOST_GLIBC={}",
        libc.split_whitespace().nth(1).unwrap()
    );
}

pub(crate) fn main() {
    assert_eq!(
        env::var("TARGET").as_deref(),
        Ok("x86_64-unknown-linux-gnu"),
        "the bootstrap supports Linux x86-64 only"
    );
    assert_eq!(
        output(LLVM, &["--version"]),
        VERSION,
        "LLVM version differs from the bootstrap pin"
    );
    for tool in [CLANG, CXX, LLD, AR] {
        let version = output(tool, &["--version"]);
        assert!(
            version
                .lines()
                .take(2)
                .any(|line| line.split_whitespace().any(|word| word == VERSION)),
            "{tool} must be version {VERSION}, found {version}"
        );
        println!("cargo:rerun-if-changed={tool}");
    }
    println!("cargo:rerun-if-changed={LLVM}");
    println!("cargo:rerun-if-changed=native/bridge.cpp");
    println!("cargo:rerun-if-changed=native/runtime.cpp");
    println!("cargo:rerun-if-changed=build.rs");
    let dir = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR is set by Cargo"));
    host_inputs(&dir);
    let bridge = dir.join("bridge.o");
    let mut args: Vec<String> = output(LLVM, &["--cxxflags"])
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    args.extend(
        [
            "-std=c++20",
            "-fno-exceptions",
            "-fno-rtti",
            "-fPIC",
            "-O2",
            "-c",
            "native/bridge.cpp",
            "-o",
        ]
        .map(str::to_owned),
    );
    args.push(bridge.display().to_string());
    run(CXX, &args);
    archive(&dir, "meowy_bridge", &bridge);
    let runtime = dir.join("runtime.o");
    let mut args: Vec<String> = [
        "-std=c++20",
        "--target=x86_64-unknown-linux-gnu",
        "-march=x86-64",
        "-mtune=generic",
        "-fno-exceptions",
        "-fno-rtti",
        "-fno-stack-protector",
        "-ffunction-sections",
        "-fdata-sections",
        "-fPIC",
        "-O2",
        "-Wall",
        "-Wextra",
        "-Werror",
        "-I../runtime/include",
        "-c",
        "native/runtime.cpp",
        "-o",
    ]
    .map(str::to_owned)
    .to_vec();
    args.push(runtime.display().to_string());
    run(CXX, &args);
    let runtime = archive(&dir, "meowy_runtime", &runtime);
    for header in ["cleanup.hpp", "generated.hpp", "owned.hpp", "strings.hpp"] {
        println!("cargo:rerun-if-changed=../runtime/include/meowy/{header}");
    }
    let source = args
        .iter()
        .position(|arg| arg == "native/runtime.cpp")
        .unwrap();
    let dest = args.len() - 1;
    args.extend(["-I../runtime/include".into()]);
    for name in ["cleanup", "owned", "generated", "strings"] {
        let path = format!("../runtime/src/{name}.cpp");
        println!("cargo:rerun-if-changed={path}");
        let object = dir.join(format!("{name}.o"));
        args[source] = path;
        args[dest] = object.display().to_string();
        run(CXX, &args);
        run(
            AR,
            &[
                "rcsD".into(),
                runtime.display().to_string(),
                object.display().to_string(),
            ],
        );
    }

    println!("cargo:rustc-link-search=native={}", dir.display());
    println!("cargo:rustc-link-lib=static=meowy_bridge");
    for flag in output(LLVM, &["--ldflags", "--libs", "--system-libs"]).split_whitespace() {
        if let Some(path) = flag.strip_prefix("-L") {
            println!("cargo:rustc-link-search=native={path}");
        } else if let Some(name) = flag.strip_prefix("-l") {
            println!("cargo:rustc-link-lib={name}");
        } else {
            panic!("unsupported llvm-config linker flag {flag}");
        }
    }
    println!("cargo:rustc-link-lib=stdc++");
    let compiler = env::var("RUSTC").expect("Cargo sets RUSTC");
    let rust = output(&compiler, &["--version"]);
    let version = rust.split_whitespace().nth(1).expect("rustc version");
    println!("cargo:rustc-env=MEOWY_RUST_VERSION={version}");
    println!("cargo:rustc-env=MEOWY_CLANG={CLANG}");
    println!("cargo:rustc-env=MEOWY_LLD={LLD}");
    println!("cargo:rustc-env=MEOWY_LLVM_VERSION={VERSION}");
    println!(
        "cargo:rustc-env=MEOWY_RUNTIME_ARCHIVE={}",
        runtime.display()
    );
}
