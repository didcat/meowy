use super::file_modules::case;
use super::fs;
use super::projects::{command, rejects};

#[test]
pub(crate) fn unused_helpers_check_signatures_and_effects_before_lock_replacement() {
    let base = r#"->build:{->entry:"main.mwy"}"#;
    let tree = case(r#"@"debug".print("entry")"#, &[("mod.mwy", base)]);
    let path = tree.path.join("mod.mwy");
    let lock = tree.path.join("mod.lock");
    fs::write(
        &path,
        format!("width:3;f<int32>:(v<int32>){{->v+width}};alias:f;g:(){{->alias(1)}};{base}"),
    )
    .unwrap();
    let resolved = command(&tree.path, &["deps", "resolve"]);
    assert!(
        resolved.status.success() && resolved.stdout.is_empty(),
        "{resolved:?}"
    );
    let before = fs::read(&lock).unwrap();
    for profile in ["debug", "release"] {
        let ran = command(&tree.path, &["run", "--profile", profile]);
        assert!(ran.status.success(), "{ran:?}");
        assert_eq!(ran.stdout, b"entry\n");
    }
    for (input, code, site) in [
        ("f<int32>:(){->missing}", "E201", "missing"),
        ("f<int32>:(){->false}", "E207", "false"),
        (
            r#"clock:@"time";f<null>:(){clock.now()}"#,
            "E505",
            "clock.now()",
        ),
        (
            r#"f<null>:(){e:@"env";read:e.snapshot;read(null)}"#,
            "E505",
            "read(null)",
        ),
        (
            r#"d:@"debug";f<null>:(){d.print("bad")}"#,
            "E505",
            r#"d.print("bad")"#,
        ),
    ] {
        let src = format!("#é#\n{input};{base}");
        fs::write(&path, &src).unwrap();
        let err = rejects(&tree.path, &["deps", "update"], code, &path);
        assert!(
            err.contains(&format!("\"start\":{},", src.find(site).unwrap())),
            "{err}"
        );
        assert_eq!(fs::read(&lock).unwrap(), before);
    }
}
