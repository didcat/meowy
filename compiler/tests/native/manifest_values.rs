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

#[test]
pub(crate) fn sizes_keep_the_target_usize_width_in_project_settings_and_exports() {
    let tree = case(
        r#"m:@"lib";d:@"debug";n<usize>:m.count;z<usize>:m.live;a<m.Row>:[2,4]
           d.print(n);d.print(m.bytes);d.print(z);d.print(m.read());d.print(a[2])"#,
        &[
            ("mod.mwy", ROOT),
            (
                "lib/mod.mwy",
                r#"data:{->xs:[5,6];->text:"é🐈"};size:41;c:data.xs.size()
                ->build:{->jobs:c}
                ->export:{
                    ->count:c;->bytes:data.text.size();->live:data.xs.size()
                    -><Row>:<int32[c]>
                    ->read<usize>:(){->data.xs.size()}
                }"#,
            ),
        ],
    );
    for profile in ["debug", "release"] {
        let ran = command(&tree.path, &["run", "--profile", profile]);
        assert!(ran.status.success(), "{ran:?}");
        assert_eq!(ran.stdout, b"2\n6\n2\n2\n4\n");
    }
    fs::write(&tree.source, r#"m:@"lib";x<int32>:m.count"#).unwrap();
    rejects(&tree.path, &["check"], "E207", &tree.source);

    let manifest = tree.path.join("lib/mod.mwy");
    for (body, code) in [
        (
            r#"record:{->size:@"debug".print};record.size("forbidden")"#,
            "E505",
        ),
        ("xs:[2,4];n:xs.size(1)", "E212"),
        (r#"->build:{->jobs:"".size()}"#, "E505"),
    ] {
        fs::write(&manifest, format!("{body};->export:{{}}")).unwrap();
        rejects(&tree.path, &["deps", "resolve"], code, &manifest);
    }
}

#[test]
pub(crate) fn scalar_annotations_retain_widths_in_exports_functions_and_required_guards() {
    let tree = case(
        r#"m:@"lib";d:@"debug";low<int8>:m.low;high<uint64>:m.high
           single<float32>:m.single;row<m.Row>:[7,9]
           d.print(low);d.print(high);d.print(single);d.print(m.label);d.print(m.on)
           d.print(m.read());d.print(row[2]);d.print(m.direct)"#,
        &[
            ("mod.mwy", ROOT),
            (
                "lib/mod.mwy",
                r#"min<int8>:-128;max<uint64>:18446744073709551615
                single<float32>:1.25;tag<string>:"hello";opts:{->on<boolean>:true;->width<uint8>:2}
                ->export:{
                    ->low:min;->high:max;->single:single;->label:tag;->on:opts.on
                    ->direct<int64>:-9223372036854775808
                    ->read<int8>:(){->min}
                    -><Row>:{|opts.on|-><int32[opts.width]>}
                }"#,
            ),
        ],
    );
    for profile in ["debug", "release"] {
        let ran = command(&tree.path, &["run", "--profile", profile]);
        assert!(ran.status.success(), "{ran:?}");
        assert_eq!(
            ran.stdout,
            b"-128\n18446744073709551615\n1.25\nhello\ntrue\n-128\n9\n-9223372036854775808\n"
        );
    }
    fs::write(&tree.source, r#"m:@"lib";x<int32>:m.low"#).unwrap();
    rejects(&tree.path, &["check"], "E207", &tree.source);
}

#[test]
pub(crate) fn operators_keep_fixed_inputs_and_use_actual_facade_contexts() {
    let tree = case(
        r#"m:@"lib";d:@"debug";n<uint8>:m.n;d.print(n);d.print(m.k);d.print(m.valid)
           d.print(m.selected);d.print(m.wide)"#,
        &[
            ("mod.mwy", ROOT),
            (
                "lib/mod.mwy",
                r#"cfg:{->n<uint8>:3};n:2*cfg.n+1;k: -17%5;flag:!(cfg.n<2)
                entries:[1,4,9]
                ->export:{->n:n;->k:k;->valid:flag;->selected:entries[cfg.n-1]
                    ->wide<uint64>:2147483647+1}"#,
            ),
        ],
    );
    for profile in ["debug", "release"] {
        let ran = command(&tree.path, &["run", "--profile", profile]);
        assert!(ran.status.success(), "{ran:?}");
        assert_eq!(ran.stdout, b"7\n-2\ntrue\n4\n2147483648\n");
    }
}

#[test]
pub(crate) fn inferred_size_operands_in_manifest_records_keep_their_width() {
    let tree = case(
        r#"m:@"lib";d:@"debug";a<usize>:m.count;b<usize>:m.bytes;d.print(a);d.print(b)"#,
        &[
            ("mod.mwy", ROOT),
            (
                "lib/mod.mwy",
                r#"value:{->items:[3,5];->text:"é🐈"}
              count:1+value.items.size();bytes:2*value.text.size()
              ->export:{->count:count;->bytes:bytes}"#,
            ),
        ],
    );
    for profile in ["debug", "release"] {
        let ran = command(&tree.path, &["run", "--profile", profile]);
        assert!(ran.status.success(), "{ran:?}");
        assert_eq!(ran.stdout, b"3\n12\n");
    }
}

#[test]
pub(crate) fn floating_expressions_round_each_step_and_retain_unordered_comparisons() {
    let tree = case(
        r#"m:@"lib";d:@"debug";a<float32>:m.single;b<float64>:m.double
            d.print(a);d.print(b);d.print(m.equal);d.print(m.unequal)
            d.print(m.less);d.print(m.negative);d.print(m.same);d.print(m.infinite)
            d.print(m.nan!=m.nan);d.print(1.0/m.signed<0.0)"#,
        &[
            ("mod.mwy", ROOT),
            (
                "lib/mod.mwy",
                r#"
                small<float32>:16777216.0;big<float64>:16777216.0
                single:(small+1.0)-small;double:(1.0+big)-big
                nan<float32>:0.0/0.0;inf<float32>:3.4028235e38*2.0;zero<float64>:-0.0
                equal:nan==nan;unequal:nan!=nan;less:nan<1.0
                negative:1.0/zero<0.0;normal:zero==0.0;infinite:inf>3.4028235e38
                ->export:{
                    ->single:single;->double:double;->equal:equal;->unequal:unequal
                    ->less:less;->negative:negative;->same:normal;->infinite:infinite
                    ->nan:nan;->signed:zero
                }"#,
            ),
        ],
    );
    for profile in ["debug", "release"] {
        let ran = command(&tree.path, &["run", "--profile", profile]);
        assert!(ran.status.success(), "{ran:?}");
        assert_eq!(
            ran.stdout,
            b"0\n1\nfalse\ntrue\nfalse\ntrue\ntrue\ntrue\ntrue\ntrue\n"
        );
    }
    let manifest = tree.path.join("lib/mod.mwy");
    fs::write(&manifest, "a<float32>:1.5;b<float64>:1.5;c:a+b;->export:{}").unwrap();
    rejects(&tree.path, &["check"], "E213", &manifest);
}

#[test]
pub(crate) fn skipped_operands_never_run_or_hide_forbidden_calls() {
    let tree = case(
        r#"m:@"lib";d:@"debug";d.print(m.first);d.print(m.second);d.print(m.third)"#,
        &[
            ("mod.mwy", ROOT),
            (
                "lib/mod.mwy",
                r#"rows:[1,2];first:false&&rows[0]==1
                second:true||1/0==0;third:second&&(!first||1/0>0)
                ->export:{->first:first;->second:second;->third:third}"#,
            ),
        ],
    );
    for profile in ["debug", "release"] {
        let ran = command(&tree.path, &["run", "--profile", profile]);
        assert!(ran.status.success(), "{ran:?}");
        assert_eq!(ran.stdout, b"false\ntrue\ntrue\n");
    }
    assert!(command(&tree.path, &["deps", "resolve"]).status.success());
    let path = tree.path.join("lib/mod.mwy");
    let lock = tree.path.join("mod.lock");
    let before = fs::read(&lock).unwrap();
    for (expr, code) in [
        (r#"true||e.snapshot(null)"#, "E505"),
        (r#"true||f("never")"#, "E505"),
        ("true&&1/0>0", "E107"),
        ("false||[1,2][0]>0", "E101"),
        ("false&&missing", "E201"),
    ] {
        fs::write(
            &path,
            format!(r#"e:@"env";f:@"debug".print;flag:{expr};->export:{{}}"#),
        )
        .unwrap();
        rejects(&tree.path, &["deps", "update"], code, &path);
        assert_eq!(fs::read(&lock).unwrap(), before);
    }
}

#[test]
pub(crate) fn lazy_facades_validate_imported_members_and_transitive_effects_in_context() {
    let tree = case(
        r#"lib:@"lib";@"debug".print(lib.ok);lib.run()"#,
        &[
            ("mod.mwy", ROOT),
            ("lib/mod.mwy", ""),
            (
                "lib/data.mwy",
                r#"@"debug".print("init")
                private:true;->ready:true;->pure<boolean>:(){->false}
                side<null>:(){@"debug".print("runtime")}
                ->effect<boolean>:(){side();->false}"#,
            ),
        ],
    );
    let path = tree.path.join("lib/mod.mwy");
    let manifest = |condition: &str| {
        format!(
            r#"->export:{{data:@"./data.mwy";->ok:{condition};->run<null>:(){{data.effect()}}}}"#
        )
    };
    for (condition, expected) in [
        ("false&&data.ready", "false"),
        ("true||data.pure()", "true"),
        ("(1==2)&&[1,2][0]>0", "false"),
        ("!true&&[1,2][0]>0", "false"),
    ] {
        fs::write(&path, manifest(condition)).unwrap();
        let deps = command(&tree.path, &["deps", "resolve"]);
        assert!(deps.status.success() && deps.stdout.is_empty(), "{deps:?}");
        for profile in ["debug", "release"] {
            let ran = command(&tree.path, &["run", "--profile", profile]);
            assert!(ran.status.success(), "{ran:?}");
            assert_eq!(
                ran.stdout,
                format!("init\n{expected}\nruntime\n").as_bytes()
            );
        }
    }
    let lock = tree.path.join("mod.lock");
    let before = fs::read(&lock).unwrap();
    for (condition, code, detail) in [
        ("true||data.private", "E201", "private"),
        ("false&&data.effect()", "E505", "side"),
        ("(1==2)&&data.effect()", "E505", "side"),
        ("(1==1)&&[1,2][0]>0", "E101", "position"),
        (r#"false&&@"debug".panic("bad")"#, "E505", "debug"),
        (r#"true||@"env".snapshot(null)"#, "E505", "env.snapshot"),
        (
            r#"true||({f<boolean>:(){@"debug".print("bad");->true};->f()})"#,
            "E505",
            "debug.print",
        ),
    ] {
        fs::write(&path, manifest(condition)).unwrap();
        for args in [&["check"][..], &["deps", "update"]] {
            let msg = rejects(&tree.path, args, code, &path);
            assert!(msg.contains(detail), "{msg}");
            assert_eq!(fs::read(&lock).unwrap(), before);
        }
    }
}
