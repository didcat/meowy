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

#[test]
pub(crate) fn diamond_facades_share_one_module_and_keep_sibling_import_order() {
    let tree = case(
        r#"b:@"right";a:@"left";d:@"debug";x<a.shared.Code>:4
            y<b.shared.Code>:x;d.print(a.shared.inc(y)+b.shared.n)"#,
        &[
            (
                "mod.mwy",
                r#"->import:{->left:{->path:"a"};->right:{->path:"b"}};->build:{->entry:"main.mwy"}"#,
            ),
            (
                "a/mod.mwy",
                r#"->import:{->value:{->path:"../value"}};->export:{->shared:@"value";->mark:@"./mark.mwy"}"#,
            ),
            (
                "b/mod.mwy",
                r#"->import:{->data:{->path:"../a/../value"}};->export:{->shared:@"data";->mark:@"./mark.mwy"}"#,
            ),
            ("a/mark.mwy", r#"@"debug".print("a")"#),
            ("b/mark.mwy", r#"@"debug".print("b")"#),
            (
                "value/mod.mwy",
                r#"->export:{m:@"./thing.mwy";->n:m.n;-><Code>:<m.Code>;->inc<(int32)->int32>:m.inc}"#,
            ),
            (
                "value/thing.mwy",
                r#"@"debug".print("single");->n:4;-><Code>:<int32>;->inc<int32>:(n<int32>){->n+1}"#,
            ),
        ],
    );
    for profile in ["debug", "release"] {
        let output = command(&tree.path, &["run", "--profile", profile]);
        assert!(output.status.success(), "{output:?}");
        assert_eq!(output.stdout, b"single\nb\na\n9\n");
    }
}

#[test]
pub(crate) fn shared_external_file_has_independent_identity_in_each_package() {
    let shared = r#"->export:{->api:@"shared/source.mwy"}
        ->import:{->aliases:{->shared:"../shared";->own:"./src"}}"#;
    let tree = case(
        "",
        &[
            (
                "app/mod.mwy",
                r#"->import:{->left:{->path:"../left"};->right:{->path:"../right"}};->build:{->entry:"main.mwy"}"#,
            ),
            (
                "app/main.mwy",
                r#"r:@"right";l:@"left";@"debug".print(r.api.n+l.api.n)"#,
            ),
            ("left/mod.mwy", shared),
            ("right/mod.mwy", shared),
            ("left/src/item.mwy", "->n:10"),
            ("right/src/item.mwy", "->n:20"),
            (
                "shared/source.mwy",
                r#"m:@"own/item.mwy";@"debug".print(m.n);->n:m.n"#,
            ),
        ],
    );
    let app = tree.path.join("app");
    for profile in ["debug", "release"] {
        let output = command(&app, &["run", "--profile", profile]);
        assert!(output.status.success(), "{output:?}");
        assert_eq!(output.stdout, b"20\n10\n30\n");
    }
}

#[test]
pub(crate) fn transitive_dependencies_obey_root_authority_before_application_checking() {
    let tree = case(
        "unknown",
        &[
            ("mod.mwy", ROOT),
            ("lib/mod.lock", "ignored"),
            (
                "lib/mod.mwy",
                r#"->import:{->remote:{->fetch:"https://example.com/lib.git";->tag:"v1"}}"#,
            ),
        ],
    );
    let manifest = tree.path.join("lib/mod.mwy");
    rejects(&tree.path, &["check"], "E503", &manifest);
    fs::write(
        &manifest,
        r#"->import:{->back:{->path:".."}};->export:{->back:@"back"}"#,
    )
    .unwrap();
    let error = rejects(&tree.path, &["check"], "E502", &manifest);
    assert!(error.contains("back") && error.contains("mod.mwy ->"));
    fs::write(
        &manifest,
        r#"->build:{->native:["not-used.a"]};->export:{->api:@"./missing.mwy"}"#,
    )
    .unwrap();
    fs::write(&tree.source, "->0").unwrap();
    let checked = command(&tree.path, &["check"]);
    assert!(checked.status.success(), "{checked:?}");
    assert_eq!(
        fs::read_to_string(tree.path.join("lib/mod.lock")).unwrap(),
        "ignored"
    );
    assert!(!tree.path.join("mod.lock").exists());
}

#[test]
pub(crate) fn invalid_root_lock_syntax_stops_all_commands_using_the_original_bytes() {
    let tree = case(
        "unresolved",
        &[("mod.mwy", r#"->build:{->entry:"main.mwy"}"#)],
    );
    let path = tree.path.join("mod.lock");
    let example = include_str!("../../../docs/schemas/examples/mod.lock");
    for bytes in [
        b"\xffbad".to_vec(),
        b"null".to_vec(),
        b"{}".to_vec(),
        example
            .replace("\"version\": 1", "\"version\": 8")
            .into_bytes(),
        example
            .replace("\"source\":", "\"source\":\"a\",\"source\":")
            .into_bytes(),
    ] {
        fs::write(&path, &bytes).unwrap();
        for action in ["check", "build", "run"] {
            let error = rejects(&tree.path, &[action], "E503", &path);
            assert!(error.contains("invalid mod.lock"));
            assert_eq!(fs::read(&path).unwrap(), bytes);
            assert!(!tree.path.join("build").exists());
        }
    }
}

#[test]
pub(crate) fn lock_requests_use_the_declaring_package_identity_and_exact_selector() {
    let root = r#"->import:{->helpers:{->path:"lib"}};->build:{->entry:"main.mwy"}"#;
    let dep =
        r#"->import:{->geometry:{->fetch:"https://example.com:443/geometry.git";->ref:"main"}}"#;
    let tree = case("unresolved", &[("mod.mwy", root), ("lib/mod.mwy", dep)]);
    let manifest = tree.path.join("lib/mod.mwy");
    let path = tree.path.join("mod.lock");
    let example = include_str!("../../../docs/schemas/examples/mod.lock");
    for (origin, expected) in [("local:.", "missing"), ("local:lib", "conflicts")] {
        let lock = example.replace("local:.", origin);
        fs::write(&path, &lock).unwrap();
        let error = rejects(&tree.path, &["check"], "E503", &manifest);
        for text in [expected, "local:lib", "geometry", "refs/heads/main"] {
            assert!(error.contains(text), "{error}");
        }
        assert_eq!(fs::read_to_string(&path).unwrap(), lock);
    }
    fs::write(&manifest, "->export:{}").unwrap();
    fs::write(&path, example.replace("local:.", "local:stale")).unwrap();
    let error = rejects(&tree.path, &["check"], "E503", &path);
    assert!(error.contains("requests[0].from"));
}

#[test]
pub(crate) fn exports_see_prior_manifest_values_without_leaking_their_scope() {
    let tree = case(
        r#"m:@"lib";d:@"debug";d.print(m.initial);d.print(m.after);d.print(m.tag)
           d.print(m.name);d.print(m.number);v<m.Row>:[1,2,3];d.print(v[3])
           d.print(m.add(4));d.print(m.check());d.print(m.identity(9))"#,
        &[
            ("mod.mwy", ROOT),
            (
                "lib/mod.mwy",
                r#"
                size:3;opts:{->n:size;->ok:true};10:{->4:11}
                true:"cat";->build:{->profile:"release"}
                ->export:{
                    ->initial:size;-><Row>:<int32[size]>
                    size:5;->after:size;->tag:true;->name:build.profile;->number:10.4
                    ->add<int32>:(v<int32>){->v+opts.n}
                    ->check<boolean>:(){->opts.ok}
                    ->identity<int32>:(size<int32>){->size}
                }"#,
            ),
        ],
    );
    for profile in ["debug", "release"] {
        let checked = command(&tree.path, &["check", "--profile", profile]);
        assert!(
            checked.status.success() && checked.stdout.is_empty(),
            "{checked:?}"
        );
        let run = command(&tree.path, &["run", "--profile", profile]);
        assert!(run.status.success(), "{run:?}");
        assert_eq!(run.stdout, b"3\n5\ncat\nrelease\n11\n3\n7\ntrue\n9\n");
    }
    for source in ["n:size", r#"m:@"lib";n:m.opts"#, r#"m:@"lib";n:m.build"#] {
        fs::write(&tree.source, source).unwrap();
        rejects(&tree.path, &["check"], "E201", &tree.source);
    }
}

#[test]
pub(crate) fn manifest_inputs_retain_fixed_widths_spans_and_forbidden_effects() {
    let tree = case(r#"m:@"lib""#, &[("mod.mwy", ROOT), ("lib/mod.mwy", "")]);
    let path = tree.path.join("lib/mod.mwy");
    for (declarations, body, code, site) in [
        ("width:3", "->n<uint8>:width", "E207", "width"),
        ("width:2147483648", "->n:width", "E216", "width"),
        ("", "->n:later", "E201", "later"),
        ("", "->f<int32>:(){->later}", "E201", "later"),
        (
            r#"d:@"debug";log:d.print"#,
            r#"log("never")"#,
            "E505",
            "log",
        ),
        (
            r#"e:@"env""#,
            "->vars:e.snapshot(null)",
            "E505",
            "e.snapshot",
        ),
    ] {
        let source = format!("#é#\n{declarations}\n->export:{{{body}}}\nlater:4");
        fs::write(&path, &source).unwrap();
        for action in [&["check"][..], &["deps", "resolve"]] {
            let error = rejects(&tree.path, action, code, &path);
            let offset = source.find(body).unwrap() + body.find(site).unwrap();
            assert!(error.contains(&format!("\"start\":{offset},")), "{error}");
            assert!(!tree.path.join("mod.lock").exists());
        }
    }
}

#[test]
pub(crate) fn manifest_record_projections_supply_exported_capacities_in_both_profiles() {
    let tree = case(
        r#"m:@"lib";v<m.Row>:[3,5,7];w<m.Next>:[2,4,6,8];d:@"debug";d.print(v[3]);d.print(w[4])"#,
        &[
            ("mod.mwy", ROOT),
            (
                "lib/mod.mwy",
                r#"
                limits:{->shape:{->width:3;->ok:true}}
                ->export:{
                    -><Row>:<int32[(limits.shape).width]>
                    -><Next>:{|limits.shape.ok|-><int32[limits.shape.width+1]>}
                }"#,
            ),
        ],
    );
    for profile in ["debug", "release"] {
        let run = command(&tree.path, &["run", "--profile", profile]);
        assert!(run.status.success(), "{run:?}");
        assert_eq!(run.stdout, b"7\n8\n");
    }
}
