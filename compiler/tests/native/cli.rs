use super::Case;
use std::fs;
use std::process::Command;

#[test]
pub fn checking_never_runs_application_effects() {
    let case = Case::new("d:@\"debug\";d.print(\"must not run\");d.panic(\"must not panic\")");
    let result = case.command("check", &[]);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(result.stdout.is_empty());
    assert!(!case.path.join("build").exists());
}

#[test]
pub fn rejection_codes_and_original_byte_spans_are_stable() {
    for (source, code) in [
        ("x<int8>:-(128)", "E216"),
        ("value:?", "E001"),
        ("value:1__0", "E201"),
        ("x:missing", "E201"),
        ("x:1;x:2", "E203"),
        ("x:{->1;->2}", "E205"),
        ("f<int32>:(){}", "E204"),
        ("x<int8>:127+1", "E107"),
        ("x<int32>:1;y<int64>:2;z:x+y", "E213"),
        ("|1|{}", "E215"),
        ("f<int32>:(){->1};v:f==f", "E222"),
    ] {
        let result = Case::new(source).command("check", &["--json"]);
        assert_eq!(result.status.code(), Some(1));
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert!(
            stderr.contains(&format!("\"code\":\"{code}\"")),
            "{source}: {stderr}"
        );
        assert!(result.stdout.is_empty());
    }
    let result = Case::new("#é#\r\nx:1__0").command("check", &["--json"]);
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert!(stderr.contains("\"start\":8"), "{stderr}");
    assert!(stderr.contains("\"line\":2"), "{stderr}");
}

#[test]
pub fn output_is_an_elf_and_remains_intact_when_rebuild_fails() {
    let case = Case::new("d:@\"debug\";d.print(42)");
    let output = case.path.join("app");
    let result = case.command(
        "build",
        &[
            "--output",
            output.to_str().unwrap(),
            "--emit-llvm",
            "app.ll",
        ],
    );
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let bytes = fs::read(&output).unwrap();
    assert_eq!(&bytes[..4], b"\x7fELF");
    assert!(
        fs::read_to_string(case.path.join("app.ll"))
            .unwrap()
            .contains("target triple")
    );
    fs::write(&case.source, "x:unknown").unwrap();
    assert_eq!(
        case.command("build", &["--output", output.to_str().unwrap()])
            .status
            .code(),
        Some(1)
    );
    assert_eq!(fs::read(&output).unwrap(), bytes);
    let failed = case.command("run", &[]);
    assert_eq!(failed.status.code(), Some(1));
    assert!(failed.stdout.is_empty());
}

#[test]
pub(crate) fn application_status_uses_the_saved_primary_only_on_normal_completion() {
    for (source, code, out) in [
        ("->0", 0, ""),
        ("->37", 37, ""),
        ("->-1", 255, ""),
        ("->257", 1, ""),
        ("->name:7", 0, ""),
        ("->tag:true;->9", 9, ""),
        (r#"d:@"debug";n:=23;->n;n=42;d.print(n)"#, 23, "42\n"),
        (r#"f<int32>:(x<int32>){->x+7};->f(2)"#, 9, ""),
    ] {
        let case = Case::new(source);
        for profile in ["debug", "release"] {
            let result = case.command("run", &["--profile", profile]);
            assert_eq!(result.status.code(), Some(code), "{source}: {result:?}");
            assert_eq!(result.stdout, out.as_bytes());
            assert!(result.stderr.is_empty(), "{result:?}");
        }
    }
    let case = Case::new(r#"d:@"debug";->87;d.print("before");d.panic("failed")"#);
    for profile in ["debug", "release"] {
        let result = case.command("run", &["--profile", profile]);
        assert_eq!(result.status.code(), Some(1));
        assert_eq!(result.stdout, b"before\n");
        assert!(result.stderr.starts_with(b"panic[P006]: failed"));
    }
}

#[test]
pub(crate) fn an_imported_primary_cannot_replace_the_application_exit_status() {
    let files = [("dep.mwy", r#"@"debug".print("init");->7"#)];
    for (source, expected) in [
        (r#"m:@"./dep.mwy";->m+2"#, 9),
        (r#"m:@"./dep.mwy";->label:"ok";->m+30"#, 37),
        (r#"m:@"./dep.mwy";->value:m+10"#, 0),
        (r#"m:@"./dep.mwy";->null"#, 0),
    ] {
        let case = super::file_modules::case(source, &files);
        for profile in ["debug", "release"] {
            let check = case.command("check", &["--profile", profile]);
            assert!(
                check.status.success() && check.stdout.is_empty() && check.stderr.is_empty(),
                "{check:?}"
            );
            let run = case.command("run", &["--profile", profile]);
            assert_eq!(run.status.code(), Some(expected), "{source}: {run:?}");
            assert_eq!(run.stdout, b"init\n");
            assert!(run.stderr.is_empty(), "{run:?}");
        }
    }
}

#[test]
pub(crate) fn invalid_application_results_reject_before_output_or_initialization() {
    for source in [
        "->true",
        "->name:1;->\"failed\"",
        "->3.5",
        "n<uint32>:2;->n",
        "n<int16>:2;->n",
        r#"m:@"./dep.mwy";->m.label"#,
    ] {
        let case = super::file_modules::case(
            source,
            &[("dep.mwy", r#"@"debug".print("init");->label:"ok""#)],
        );
        for action in ["check", "build", "run"] {
            let result = case.command(action, &["--json"]);
            assert_eq!(result.status.code(), Some(1), "{source}: {result:?}");
            assert!(result.stdout.is_empty() && !case.path.join("build").exists());
            let error = String::from_utf8_lossy(&result.stderr);
            assert!(
                error.contains("\"code\":\"E506\"") && error.contains("main.mwy"),
                "{error}"
            );
            assert!(
                error.contains(&format!("\"start\":{}", source.rfind("->").unwrap() + 2)),
                "{error}"
            );
        }
    }
    super::file_modules::case(
        r#"m:@"./dep.mwy";@"debug".print(m.label)"#,
        &[("dep.mwy", "->true;->label:\"ok\"")],
    )
    .runs(b"ok\n");
}

#[test]
pub fn protected_inputs_and_usage_errors_are_rejected() {
    let case = Case::new("x:1");
    assert_eq!(
        case.command("build", &["--output", case.source.to_str().unwrap()])
            .status
            .code(),
        Some(2)
    );
    assert_eq!(fs::read_to_string(&case.source).unwrap(), "x:1");
    assert_eq!(
        case.command("build", &["--output", "mod.lock"])
            .status
            .code(),
        Some(2)
    );
    assert_eq!(
        case.command("check", &["--output", "app"]).status.code(),
        Some(2)
    );
    let result = case.command(
        "check",
        &["--target", "aarch64-unknown-linux-gnu", "--json"],
    );
    assert_eq!(result.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&result.stderr).contains("E507"));
    #[cfg(unix)]
    {
        let hard = case.path.join("hard");
        fs::hard_link(&case.source, &hard).unwrap();
        assert_eq!(
            case.command("build", &["--output", hard.to_str().unwrap()])
                .status
                .code(),
            Some(2)
        );
        let sym = case.path.join("sym");
        std::os::unix::fs::symlink(&case.source, &sym).unwrap();
        assert_eq!(
            case.command("build", &["--output", sym.to_str().unwrap()])
                .status
                .code(),
            Some(2)
        );
    }
}

#[test]
pub fn unavailable_features_and_manifests_are_explicit() {
    let case = Case::new("values<int32[]>:[]");
    let result = case.command("check", &["--json"]);
    assert_eq!(result.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&result.stderr).contains("B001"));
    fs::write(&case.source, "x:1").unwrap();
    fs::write(case.path.join("mod.mwy"), "->build:{->entry:\"main.mwy\"}").unwrap();
    for profile in ["debug", "release"] {
        for action in ["check", "run"] {
            let result = Command::new(env!("CARGO_BIN_EXE_meowy"))
                .arg(action)
                .arg(&case.source)
                .args(["--json", "--profile", profile])
                .output()
                .unwrap();
            assert!(result.status.success(), "{result:?}");
            assert!(result.stdout.is_empty() && result.stderr.is_empty());
        }
    }
    fs::write(case.path.join("mod.mwy"),
        r#"->build:{->entry:"main.mwy";->executor:{->allocator:"system";->workers:1;->max_tasks:2;->stack_bytes:65536}}"#).unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_meowy"))
        .arg("check")
        .arg(&case.source)
        .arg("--json")
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&result.stderr).contains("B001"));
    assert!(case.command("check", &[]).status.success());
}

#[test]
pub fn invalid_utf8_is_a_source_error() {
    let case = Case::new("");
    fs::write(&case.source, [b'x', b':', 0xff]).unwrap();
    let result = case.command("check", &["--json"]);
    assert_eq!(result.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert!(stderr.contains("\"code\":\"E001\""));
    assert!(stderr.contains("\"start\":2"));
}

#[test]
pub(crate) fn version_reports_build_inputs_without_probing_the_runtime_path() {
    let result = Command::new(env!("CARGO_BIN_EXE_meowy"))
        .arg("--version")
        .env("PATH", "")
        .env("RUSTC", "unavailable")
        .output()
        .unwrap();
    assert!(
        result.status.success() && result.stderr.is_empty(),
        "{result:?}"
    );
    let text = String::from_utf8(result.stdout).unwrap();
    for expected in [
        concat!("meowy ", env!("CARGO_PKG_VERSION"), "-bootstrap"),
        concat!("Rust ", env!("MEOWY_RUST_VERSION")),
        concat!("LLVM ", env!("MEOWY_LLVM_VERSION")),
        meowy::driver::TARGET,
        "sha256:",
    ] {
        assert!(text.contains(expected), "{text}");
    }
}
