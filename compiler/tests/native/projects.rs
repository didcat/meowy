use super::{Case, Command, Output, fs};
use std::path::Path;

pub(crate) fn command(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_meowy"))
        .current_dir(dir)
        .args(args)
        .args(["--json", "--quiet", "--offline"])
        .output()
        .unwrap()
}

#[test]
pub(crate) fn selects_entry_from_nearest_project_with_independent_overrides() {
    let case = Case::new("->4");
    let src = case.path.join("src");
    fs::create_dir(&src).unwrap();
    fs::write(src.join("start.mwy"), r#"@"debug".print("nested");->29"#).unwrap();
    fs::write(
        case.path.join("mod.mwy"),
        r#"file:"./src/start.mwy";->build:{->entry:file;->profile:"release"}"#,
    )
    .unwrap();
    let checked = command(&src, &["check"]);
    assert!(
        checked.status.success() && checked.stdout.is_empty(),
        "{checked:?}"
    );
    let output = case.path.join("build").join(meowy::driver::TARGET);
    assert!(!output.exists());
    let ran = command(&src, &["run"]);
    assert_eq!(ran.status.code(), Some(29), "{ran:?}");
    assert_eq!(ran.stdout, b"nested\n");
    assert!(output.join("release/start").is_file());
    let other = command(&src, &["run", "../main.mwy", "--profile", "debug"]);
    assert_eq!(other.status.code(), Some(4), "{other:?}");
    assert!(output.join("debug/main").is_file());
    assert!(!src.join("build").exists());
}

pub(crate) fn rejects(dir: &Path, args: &[&str], code: &str, file: &Path) -> String {
    let result = command(dir, args);
    assert_eq!(result.status.code(), Some(1), "{args:?}: {result:?}");
    assert!(result.stdout.is_empty(), "{args:?}: {result:?}");
    let error = String::from_utf8(result.stderr).unwrap();
    assert!(
        error.contains(&format!("\"code\":\"{code}\"")),
        "{args:?}: {error}"
    );
    assert!(
        error.contains(&format!("\"path\":\"{}\"", file.display())),
        "{args:?}: {error}"
    );
    error
}

#[test]
pub(crate) fn nearest_project_owns_invalid_policy_and_explicit_files_keep_it() {
    let case = Case::new("->7");
    let inner = case.path.join("nested");
    let src = inner.join("src");
    fs::create_dir_all(&src).unwrap();
    fs::write(case.path.join("mod.mwy"), r#"->build:{->entry:"main.mwy"}"#).unwrap();
    fs::write(src.join("file.mwy"), "->12").unwrap();
    assert_eq!(command(&src, &["run"]).status.code(), Some(7));
    let path = inner.join("mod.mwy");
    let source = "#é#\n->build:{->entry:\"src/file.mwy\";->jobs:0}";
    fs::write(&path, source).unwrap();
    for args in [&["check"][..], &["run", "file.mwy"], &["build", "file.mwy"]] {
        let error = rejects(&src, args, "E505", &path);
        assert!(error.contains(&format!("\"start\":{}", source.find("->jobs").unwrap())));
        assert!(!inner.join("build").exists());
    }
    assert_eq!(
        command(&src, &["run", "file.mwy", "--standalone"])
            .status
            .code(),
        Some(12)
    );
    fs::write(&path, r#"->build:{->entry:"missing.mwy"}"#).unwrap();
    rejects(&src, &["check"], "E501", &path);
    assert_eq!(command(&src, &["run", "file.mwy"]).status.code(), Some(12));
}

#[test]
pub(crate) fn command_line_target_can_override_a_valid_unavailable_manifest_target() {
    let case = Case::new("->0");
    let path = case.path.join("mod.mwy");
    fs::write(
        &path,
        r#"->build:{->entry:"main.mwy";->target:"aarch64-unknown-linux-gnu"}"#,
    )
    .unwrap();
    rejects(&case.path, &["run"], "E507", &path);
    assert!(
        command(&case.path, &["run", "--target", meowy::driver::TARGET])
            .status
            .success()
    );
    fs::write(&path, r#"->build:{->cpu:"unavailable"}"#).unwrap();
    rejects(
        &case.path,
        &["check", "main.mwy", "--target", meowy::driver::TARGET],
        "E507",
        &path,
    );
}

#[test]
pub(crate) fn missing_entry_is_usage_and_forbidden_manifest_effects_never_run() {
    let case = Case::new(r#"@"debug".print("entry")"#);
    let path = case.path.join("mod.mwy");
    assert_eq!(command(&case.path, &["run"]).status.code(), Some(2));
    fs::write(&path, "->build:{}").unwrap();
    assert_eq!(command(&case.path, &["check"]).status.code(), Some(2));
    fs::write(
        &path,
        r#"io:@"debug";emit:io.print;emit("config");->build:{->entry:"main.mwy"}"#,
    )
    .unwrap();
    for profile in ["debug", "release"] {
        let error = rejects(&case.path, &["run", "--profile", profile], "E505", &path);
        assert!(error.contains("debug.print"));
    }
    assert!(!case.path.join("build").exists());
}

#[test]
pub(crate) fn every_project_input_is_protected_through_hard_links() {
    let case = Case::new(r#"d:@"./dep.mwy";->d.code"#);
    fs::write(case.path.join("dep.mwy"), "->code:3").unwrap();
    fs::write(case.path.join("mod.mwy"), r#"->build:{->entry:"main.mwy"}"#).unwrap();
    for name in ["main", "dep", "mod"] {
        let path = case.path.join(format!("{name}.mwy"));
        let before = fs::read(&path).unwrap();
        fs::hard_link(&path, case.path.join(name)).unwrap();
        for flag in ["--output", "--emit-llvm"] {
            let output = command(&case.path, &["build", flag, name]);
            assert_eq!(output.status.code(), Some(2), "{name}: {output:?}");
            assert_eq!(fs::read(&path).unwrap(), before);
            assert_eq!(fs::read(case.path.join(name)).unwrap(), before);
        }
    }
}

#[test]
pub(crate) fn an_import_of_the_selected_application_entry_has_its_own_diagnostic() {
    let case = Case::new(r#"m:@"./dep.mwy""#);
    let dep = case.path.join("dep.mwy");
    let manifest = case.path.join("mod.mwy");
    fs::write(&manifest, r#"->build:{->entry:"main.mwy"}"#).unwrap();
    fs::write(&dep, "#é#\nentry:@\"./main.mwy\"").unwrap();
    for profile in ["debug", "release"] {
        let error = rejects(&case.path, &["run", "--profile", profile], "E506", &dep);
        assert!(
            error.contains("main.mwy") && error.contains("\"start\":11"),
            "{error}"
        );
    }
    rejects(
        &case.path,
        &["check", "main.mwy", "--standalone"],
        "E502",
        &dep,
    );
    fs::write(&dep, "->n:1").unwrap();
    fs::write(case.path.join("other.mwy"), r#"m:@"./main.mwy""#).unwrap();
    assert!(
        command(&case.path, &["check", "other.mwy"])
            .status
            .success()
    );
    fs::write(&dep, r#"m:@"./other.mwy""#).unwrap();
    rejects(&case.path, &["check", "other.mwy"], "E506", &dep);
    fs::write(&dep, r#"m:@"./dep.mwy""#).unwrap();
    rejects(&case.path, &["check"], "E502", &dep);
    assert!(!case.path.join("build").exists());
}

#[cfg(unix)]
#[test]
pub(crate) fn canonical_entry_cannot_import_itself_under_another_spelling() {
    let case = Case::new(r#"entry:@"./alternate.mwy""#);
    fs::write(case.path.join("mod.mwy"), "").unwrap();
    std::os::unix::fs::symlink("main.mwy", case.path.join("alternate.mwy")).unwrap();
    rejects(&case.path, &["check", "main.mwy"], "E506", &case.source);
}

#[test]
pub(crate) fn ordinary_commands_require_root_selections_before_source_checking() {
    let case = Case::new("unknown");
    let path = case.path.join("mod.mwy");
    let source = r#"->import:{->geometry:{->fetch:"https://example.com:443/geom.git";->ref:"main"}}
        ->build:{->entry:"main.mwy"}"#;
    fs::write(&path, source).unwrap();
    for action in ["check", "run", "build"] {
        for profile in ["debug", "release"] {
            let error = rejects(&case.path, &[action, "--profile", profile], "E503", &path);
            for expected in [
                "geometry",
                "https://example.com/geom.git",
                "refs/heads/main",
                "mod.lock",
            ] {
                assert!(error.contains(expected), "{error}");
            }
            assert_eq!(fs::read_to_string(&path).unwrap(), source);
            assert!(!case.path.join("mod.lock").exists());
            assert!(!case.path.join("build").exists());
        }
    }
    fs::write(&path, source.replace("->ref:", "->hash:")).unwrap();
    rejects(&case.path, &["check"], "E505", &path);
    fs::write(&path, source.replace("geometry", "json")).unwrap();
    rejects(&case.path, &["check"], "E508", &path);
}
