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

#[test]
pub(crate) fn calls_compute_configuration_from_typed_arguments_in_declaration_scope() {
    let root = r#"path<string>:(file<string>){->file}
        ->import:{->cfg:{->path:path("settings")}}
        ->build:{->entry:path("main.mwy")}"#;
    let input = r#"base<uint8>:3
        add<uint8>:(n<uint8>){->base+n}
        plus:add
        twice<uint8>:(base<uint8>){n:=plus(base);n=plus(n);->n}
        valid<boolean>:(n<int32>){->n==0||1/n>0}
        size:twice(4)
        ok:valid(0)
        ->export:{->width:size;->ok:ok;-><Row>:<int32[size]>}"#;
    let tree = case(
        r#"m:@"cfg";width<uint8>:m.width;row<m.Row>:[1,2];d:@"debug"
           d.print(width);d.print(m.ok);d.print(row[2])"#,
        &[("mod.mwy", root), ("settings/mod.mwy", input)],
    );
    let deps = command(&tree.path, &["deps", "resolve"]);
    assert!(deps.status.success() && deps.stdout.is_empty(), "{deps:?}");
    for profile in ["debug", "release"] {
        let run = command(&tree.path, &["run", "--profile", profile]);
        assert!(run.status.success(), "{run:?}");
        assert_eq!(run.stdout, b"10\ntrue\n2\n");
    }
    let path = tree.path.join("settings/mod.mwy");
    let lock = tree.path.join("mod.lock");
    let before = fs::read(&lock).unwrap();
    for (body, code, site) in [
        ("f<uint8>:(n<uint8>){->n+1};v:f(255)", "E107", "n+1"),
        ("f<int32>:(n<int32>){->1;dead:4/n};v:f(0)", "E107", "4/n"),
        ("f<int32>:(n<int32>){->n};v:f(false)", "E212", "false"),
        ("f<int32>:(n<int32>){->n};v:f()", "E212", "f()"),
        (
            "f<int32>:(a<int32>,b<int32>){->a};v:f(1/0,missing)",
            "E107",
            "1/0",
        ),
        ("f<int32>:(n<int32>){->f(n)};v:f(0)", "E220", "f<int32>"),
    ] {
        let text = format!("{body};->export:{{}}");
        fs::write(&path, &text).unwrap();
        let err = rejects(&tree.path, &["deps", "update"], code, &path);
        assert!(
            err.contains(&format!("\"start\":{},", text.find(site).unwrap())),
            "{err}"
        );
        if code == "E220" {
            assert!(err.contains("active source-helper calls limit 256"));
        }
        assert_eq!(fs::read(&lock).unwrap(), before);
    }
}
