use super::file_modules::case;
use super::fs;
use super::local_packages::ROOT;
use super::projects::{command, rejects};

#[test]
pub(crate) fn manifest_records_and_lists_are_typed_snapshots_with_private_bindings() {
    let tree = case(
        r#"m:@"lib";d:@"debug"
            d.print(m.data.label);d.print(m.data.items[2].ok);d.print(m.second[1].value)
            d.print(m.read());d.print(m.data.counts[1]);d.print(m.n)"#,
        &[
            ("mod.mwy", ROOT),
            (
                "lib/mod.mwy",
                r#"
                row:{hidden:42;->value:7;->ok:true}
                config:{->label:"cat";->items:[row,row];->counts:[2,3]}
                7:12;true:false
                ->export:{
                    alias:config
                    #| Public data. |# ->data:alias
                    ->second:config.items
                    ->{->n:row.value}
                    ->read<int32>:(){copy:=config.counts;copy[1]=8;->copy[1]}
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
        let ran = command(&tree.path, &["run", "--profile", profile]);
        assert!(ran.status.success(), "{ran:?}");
        assert_eq!(ran.stdout, b"cat\ntrue\n7\n8\n2\n7\n");
    }
    fs::write(&tree.source, r#"m:@"lib";x:m.data.items[1].hidden"#).unwrap();
    rejects(&tree.path, &["check"], "E201", &tree.source);
}

#[test]
pub(crate) fn explicit_manifests_cannot_reinterpret_aggregate_leaves_or_export_intrinsics() {
    let tree = case(r#"m:@"lib""#, &[("mod.mwy", ROOT), ("lib/mod.mwy", "")]);
    let path = tree.path.join("lib/mod.mwy");
    for (value, output, code) in [
        ("[7,8]", "->data<uint8[2]>:input", "E207"),
        ("{->n:4}", "->data<{n<uint8>}>:input", "E207"),
        (r#"[1,"text"]"#, "->data:input", "E207"),
        (r#"{->log:@"debug".print}"#, "->data:input", "B001"),
    ] {
        let text = format!("#é#\ninput:{value};->export:{{{output}}}");
        fs::write(&path, &text).unwrap();
        let err = rejects(&tree.path, &["check"], code, &path);
        assert!(
            err.contains(&format!("\"start\":{},", text.rfind("input").unwrap())),
            "{err}"
        );
    }
}

#[test]
pub(crate) fn deeply_shared_data_stops_before_constructing_the_export() {
    let mut source = String::from("x0:3;");
    for i in 1..=40 {
        source.push_str(&format!("x{i}:{{->inner:x{}}};", i - 1));
    }
    source.push_str("->export:{->data:x40}");
    let tree = case(
        r#"m:@"lib""#,
        &[("mod.mwy", ROOT), ("lib/mod.mwy", &source)],
    );
    let err = rejects(
        &tree.path,
        &["deps", "resolve"],
        "B001",
        &tree.path.join("lib/mod.mwy"),
    );
    assert!(
        err.contains("manifest aggregate construction budget"),
        "{err}"
    );
    assert!(!tree.path.join("mod.lock").exists());
}

#[test]
pub(crate) fn one_based_selections_resolve_configuration_paths_and_exported_records() {
    let tree = case(
        r#"m:@"lib";d:@"debug";d.print(m.value);d.print(m.first.name)"#,
        &[
            (
                "mod.mwy",
                r#"1:2;paths:["absent","lib"];files:["none.mwy","main.mwy"]
                ->import:{->lib:{->path:paths[1]}};->build:{->entry:files[1]}"#,
            ),
            (
                "lib/mod.mwy",
                r#"first:{->name:"A"};last:{->name:"B"};rows:[first,last];1:2
                ->export:{->value:rows[1].name;->first:rows[01]}"#,
            ),
        ],
    );
    for profile in ["debug", "release"] {
        let ran = command(&tree.path, &["run", "--profile", profile]);
        assert!(ran.status.success(), "{ran:?}");
        assert_eq!(ran.stdout, b"B\nA\n");
    }
    assert!(command(&tree.path, &["deps", "resolve"]).status.success());
    let lock = tree.path.join("mod.lock");
    let before = fs::read(&lock).unwrap();
    let path = tree.path.join("lib/mod.mwy");
    for (index, code) in [
        ("0", "E101"),
        ("-1", "E101"),
        ("3", "E101"),
        ("true", "E222"),
    ] {
        let src = format!("#é#\nitems:[2,5];->export:{{->value:items[{index}]}}");
        fs::write(&path, &src).unwrap();
        for args in [&["check"][..], &["deps", "update"]] {
            let err = rejects(&tree.path, args, code, &path);
            assert!(
                err.contains(&format!("\"start\":{},", src.rfind(index).unwrap())),
                "{err}"
            );
            assert_eq!(fs::read(&lock).unwrap(), before);
        }
    }
}
