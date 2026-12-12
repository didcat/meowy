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
