use super::file_modules::case;
use super::fs;
use super::projects::{command, rejects};

pub(crate) const ROOT: &str = r#"->import:{->lib:{->path:"./lib"}};->build:{->entry:"main.mwy"}"#;

#[test]
pub(crate) fn path_packages_expose_typed_facades_and_keep_their_own_aliases() {
    let tree = case(
        r#"m:@"lib";d:@"debug";d.print(m.api.n);n<m.api.Small>:255;d.print(n);d.print(m.api.inc(6))"#,
        &[
            ("mod.mwy", ROOT),
            (
                "lib/mod.mwy",
                r#"->export:{->api:@"wire/value.mwy"};->import:{->aliases:{->wire:"./src"}}
                ->build:{->profile:"release";->entry:"unused.mwy";->target:"unavailable"}"#,
            ),
            (
                "lib/src/value.mwy",
                r#"@"debug".print("init");->n:3;-><Small>:<uint8>
                ->inc<int32>:(n<int32>){->n+1}"#,
            ),
            ("lib/mod.lock", "ignored"),
            ("lib/unused.mwy", "unresolved"),
        ],
    );
    for profile in ["debug", "release"] {
        let checked = command(&tree.path, &["check", "--profile", profile]);
        assert!(
            checked.status.success() && checked.stdout.is_empty(),
            "{checked:?}"
        );
        let ran = command(&tree.path, &["run", "--profile", profile]);
        assert!(ran.status.success(), "{ran:?}");
        assert_eq!(ran.stdout, b"init\n3\n255\n7\n");
    }
    assert!(!tree.path.join("lib/build").exists());
    for name in ["lib/src/value.mwy", "wire/value.mwy", "./lib/src/value.mwy"] {
        fs::write(&tree.source, format!("m:@\"{name}\"")).unwrap();
        rejects(&tree.path, &["check"], "E501", &tree.source);
    }
}

#[test]
pub(crate) fn imported_facades_preserve_source_locations_entry_isolation_and_input_protection() {
    let tree = case(
        r#"m:@"lib""#,
        &[
            ("mod.mwy", ROOT),
            ("lib/mod.mwy", ""),
            ("lib/entry.mwy", "->1"),
        ],
    );
    let path = tree.path.join("lib/mod.mwy");
    rejects(&tree.path, &["check"], "E501", &tree.source);

    for (text, code, origin) in [
        (
            r#"->export:{->app:@"./entry.mwy"};->build:{->entry:"entry.mwy"}"#,
            "E506",
            "@",
        ),
        (r#"->export:{->n<int32>:"bad"}"#, "E207", "\"bad\""),
        (
            r#"->export:{->value:1};->build:{->jobs:0}"#,
            "E505",
            "->jobs",
        ),
        (
            r#"->export:{->value:1};->build:{->native:["lib.a"]}"#,
            "B001",
            "->native",
        ),
    ] {
        let source = format!("#é#\n{text}");
        fs::write(&path, &source).unwrap();
        let error = rejects(&tree.path, &["check"], code, &path);
        assert!(
            error.contains(&format!("\"start\":{}", source.find(origin).unwrap())),
            "{error}"
        );
    }

    fs::write(&path, r#"->export:{->api:@"./entry.mwy"}"#).unwrap();
    for (index, input) in [path, tree.path.join("lib/entry.mwy")].iter().enumerate() {
        let before = fs::read(input).unwrap();
        let output = format!("artifact{index}");
        fs::hard_link(input, tree.path.join(&output)).unwrap();
        assert_eq!(
            command(&tree.path, &["build", "--output", &output])
                .status
                .code(),
            Some(2)
        );
        assert_eq!(fs::read(input).unwrap(), before);
    }
}
