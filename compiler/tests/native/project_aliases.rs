use super::file_modules::case;
use super::fs;
use super::projects::{command, rejects};

#[test]
pub(crate) fn canonical_external_sources_use_the_declaring_projects_aliases_once() {
    let tree = case(
        "",
        &[
            (
                "app/mod.mwy",
                r#"->import:{->aliases:{->a:"../shared";->b:"./../shared";->local:"./src"}}
            ->build:{->entry:"src/main.mwy"}"#,
            ),
            (
                "app/src/main.mwy",
                r#"d:@"debug";d.print("entry");a:@"a/missing/../api.mwy";b:@"b/./api.mwy"
            c:@"../../shared/api.mwy";d.print(a.n+b.n+c.n)"#,
            ),
            (
                "shared/api.mwy",
                r#"a:@"local/values.mwy";b:@"./more.mwy";@"debug".print("api");->n:a.n+b.n"#,
            ),
            ("shared/more.mwy", r#"@"debug".print("more");->n:2"#),
            ("app/src/values.mwy", r#"@"debug".print("values");->n:5"#),
        ],
    );
    let dir = tree.path.join("app/src");
    for profile in ["debug", "release"] {
        let checked = command(&dir, &["check", "--profile", profile]);
        assert!(
            checked.status.success() && checked.stdout.is_empty(),
            "{checked:?}"
        );
        let result = command(&dir, &["run", "--profile", profile]);
        assert!(result.status.success(), "{result:?}");
        assert_eq!(result.stdout, b"values\nmore\napi\nentry\n21\n");
    }
}

#[test]
pub(crate) fn alias_errors_identify_both_sites_without_search_or_fallback() {
    let config = r#"->import:{->aliases:{->src:"lib";->lost:"gone";->bad:"file.mwy"}}"#;
    let tree = case(
        "",
        &[
            ("mod.mwy", config),
            ("lib/main.mwy", "->n:1"),
            ("file.mwy", "->n:2"),
            ("lib/folder.mwy/x", ""),
        ],
    );
    for name in [
        "src",
        "src/main",
        "src/missing.mwy",
        "src/../file.mwy",
        "src//file.mwy",
        "lost/x.mwy",
        "bad/file.mwy",
        "src/folder.mwy",
    ] {
        fs::write(&tree.source, format!("m:@\"{name}\"")).unwrap();
        let error = rejects(&tree.path, &["check", "main.mwy"], "E501", &tree.source);
        let alias = name.split('/').next().unwrap();
        let offset = config.find(&format!("->{alias}:")).unwrap();
        assert!(error.contains(&format!("mod.mwy:{offset}..")), "{error}");
        assert!(
            error.contains("\"start\":2") && error.contains("suffix"),
            "{error}"
        );
    }
    for name in ["unknown", "lib/main.mwy", "SRC/main.mwy", "/file.mwy"] {
        fs::write(&tree.source, format!("m:@\"{name}\"")).unwrap();
        rejects(&tree.path, &["check", "main.mwy"], "E501", &tree.source);
    }
    fs::write(&tree.source, "m:@\"bytes\"").unwrap();
    rejects(&tree.path, &["check", "main.mwy"], "B001", &tree.source);
}

#[cfg(unix)]
#[test]
pub(crate) fn symlink_escapes_and_nested_packages_are_rejected_after_normalization() {
    let tree = case(
        "",
        &[
            (
                "mod.mwy",
                r#"->import:{->aliases:{->src:"./lib";->other:"lib/sub";->app:"."}}"#,
            ),
            ("lib/sub/mod.mwy", ""),
            ("lib/sub/item.mwy", "->n:1"),
            ("external.mwy", "->n:2"),
        ],
    );
    std::os::unix::fs::symlink("../external.mwy", tree.path.join("lib/link.mwy")).unwrap();
    for (name, code) in [
        ("src/link.mwy", "E501"),
        ("src/sub/item.mwy", "E505"),
        ("other/item.mwy", "E505"),
        ("app/main.mwy", "E506"),
        ("app/mod.mwy", "E501"),
    ] {
        fs::write(&tree.source, format!("m:@\"{name}\"")).unwrap();
        rejects(&tree.path, &["check", "main.mwy"], code, &tree.source);
    }
}

#[test]
pub(crate) fn root_facade_is_checked_but_only_selected_modules_initialize() {
    let tree = case(
        r#"@"debug".print("entry")"#,
        &[
            (
                "mod.mwy",
                include_str!("../../../docs/guide/mod.sample.mwy"),
            ),
            (
                "codec/header.mwy",
                r#"@"debug".print("unexpected");@"debug".panic("unused");->value:1"#,
            ),
        ],
    );
    let data = tree.path.join("codec/header.mwy");
    fs::hard_link(&data, tree.path.join("artifact")).unwrap();
    assert_eq!(
        command(&tree.path, &["build", "--output", "artifact"])
            .status
            .code(),
        Some(2)
    );
    for profile in ["debug", "release"] {
        let result = command(&tree.path, &["run", "--profile", profile]);
        assert!(result.status.success(), "{result:?}");
        assert_eq!(result.stdout, b"entry\n");
    }

    fs::write(&data, "->value:missing").unwrap();
    rejects(&tree.path, &["check"], "E201", &data);
    fs::write(&data, r#"@"debug".print("header");->value:7"#).unwrap();
    fs::write(
        &tree.source,
        r#"h:@"wire/header.mwy";@"debug".print(h.value)"#,
    )
    .unwrap();
    let ran = command(&tree.path, &["run"]);
    assert!(ran.status.success(), "{ran:?}");
    assert_eq!(ran.stdout, b"header\n7\n");
}

#[test]
pub(crate) fn facade_declarations_keep_manifest_spans_and_cannot_reexport_the_entry() {
    let tree = case("->0", &[("src/data.mwy", "private:1;->n:4")]);
    let path = tree.path.join("mod.mwy");
    for (body, text, code) in [
        (r#"->m:@"./main.mwy""#, r#"@"./main.mwy""#, "E506"),
        (r#"->m:@"data/gone.mwy""#, r#"@"data/gone.mwy""#, "E501"),
        (r#"m:@"data/data.mwy";->x:m.private"#, "m.private", "E201"),
        (r#"->n<int32>:"wrong""#, r#""wrong""#, "E207"),
        (r#"@"debug".print("bad")"#, r#"@"debug".print"#, "E505"),
    ] {
        let source = format!(
            "#é#\n->export:{{{body}}}\n->import:{{->aliases:{{->data:\"src\"}}}}\n->build:{{->entry:\"main.mwy\"}}"
        );
        fs::write(&path, &source).unwrap();
        let error = rejects(&tree.path, &["check"], code, &path);
        assert!(
            error.contains(&format!("\"start\":{}", source.find(text).unwrap())),
            "{error}"
        );
    }
    fs::write(
        &path,
        r#"->export:{v:@"./src/data.mwy";#| [[v.n]] |# ->count:v.n}"#,
    )
    .unwrap();
    assert!(command(&tree.path, &["check", "main.mwy"]).status.success());
}
