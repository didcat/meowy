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

#[test]
pub(crate) fn helpers_select_arms_and_unwind_only_the_targeted_block() {
    let helper = r#"
        sum<int32>:(n<int32>)'out{
            |n==0|{'out->0;'out.leave()}
            ->n+sum(n-1)
        }
        loop_sum<int32>:(n<int32>){
            total:=0;i:=n
            'loop{
                |i==0|'loop.leave()
                total=total+i;i=i-1;'loop.restart()
            }
            ->total
        }
        cycle<int32>:(n<int32>){
            i:=0
            a:'loop{->i;|i<n|{i=i+1;'loop.restart()}}
            ->a
        }
        twice<int32>:(n<int32>){->n*2}
        nested<int32>:(b<boolean>)'out{
            ->3+twice({|b|{'out->42;'out.leave()};->5})
        }
        a:sum(255);b:loop_sum(20);c:cycle(4);d:nested(true);e:nested(false)
        ->export:{->a:a;->b:b;->c:c;->d:d;->e:e}"#;
    let tree = case(
        r#"m:@"cfg";d:@"debug";d.print(m.a);d.print(m.b);d.print(m.c);d.print(m.d);d.print(m.e)"#,
        &[
            (
                "mod.mwy",
                r#"->import:{->cfg:{->path:"settings"}};->build:{->entry:"main.mwy"}"#,
            ),
            ("settings/mod.mwy", helper),
        ],
    );
    for profile in ["debug", "release"] {
        let run = command(&tree.path, &["run", "--profile", profile]);
        assert!(run.status.success(), "{run:?}");
        assert_eq!(run.stdout, b"32640\n210\n4\n42\n13\n");
    }
    let path = tree.path.join("settings/mod.mwy");
    for (src, counter) in [
        (
            helper.replace("sum(255)", "sum(256)"),
            "active source-helper calls limit 256",
        ),
        (
            "f<null>:()'loop{'loop.restart()};v:f()".to_owned(),
            "evaluation steps limit 1000000",
        ),
    ] {
        fs::write(&path, src).unwrap();
        let err = rejects(&tree.path, &["deps", "resolve"], "E220", &path);
        assert!(err.contains(counter), "{err}");
        assert!(!tree.path.join("mod.lock").exists());
    }
}

#[test]
pub(crate) fn record_helpers_compose_project_sections_and_reset_restarted_fields() {
    let root = r#"settings:(workers<int32>){
            ->entry:"main.mwy";->jobs:workers;->profile:"release"
        }
        ->build:settings(2)
        ->import:{->cfg:{->path:"settings"}}"#;
    let package = r#"create:(n<int32>){->value:n;->next:value+1}
        more:(n<int32>){->create(n);->last:n+2}
        iterate:(steps<int32>){
            i:=0
            row:'loop{->current:i;|i<steps|{i=i+1;'loop.restart()}}
            ->total:row.current
        }
        result:more(4);final:iterate(result.next)
        ->export:{->data:result;->total:final.total}"#;
    let tree = case(
        r#"cfg:@"cfg";d:@"debug";d.print(cfg.data.value);d.print(cfg.data.next)
           d.print(cfg.data.last);d.print(cfg.total)"#,
        &[("mod.mwy", root), ("settings/mod.mwy", package)],
    );
    for profile in ["debug", "release"] {
        let run = command(&tree.path, &["run", "--profile", profile]);
        assert!(run.status.success(), "{run:?}");
        assert_eq!(run.stdout, b"4\n5\n6\n5\n");
    }
    assert!(command(&tree.path, &["deps", "resolve"]).status.success());
    let lock = tree.path.join("mod.lock");
    let before = fs::read(&lock).unwrap();
    let path = tree.path.join("mod.mwy");
    fs::write(&path, root.replace("jobs:workers", "jobs:=workers")).unwrap();
    rejects(&tree.path, &["deps", "update"], "E505", &path);
    assert_eq!(fs::read(&lock).unwrap(), before);
}

#[test]
pub(crate) fn helper_lists_retain_declared_capacity_in_empty_partial_and_nested_exports() {
    let input = r#"partial<uint8[4]>:(n<uint8>){->[n,7]}
        empty<int32[2]>:(){->[]}
        record:(){->data:partial(9)}
        many:(){->[partial(1),partial(2)]}
        v:partial(3);none:empty();row:record();rows:many()
        ->export:{->v:v;->empty:none;->row:row;->rows:rows}"#;
    let tree = case(
        r#"m:@"cfg";d:@"debug";x<uint8[4]>:m.v;y:x.add(8)
           e<int32[2]>:m.empty;r<uint8[4]>:m.row.data;s<uint8[4]>:m.rows[2]
           d.print(x.size());d.print(y[3]);d.print(e.size());d.print(r[1]);d.print(s[1])"#,
        &[
            (
                "mod.mwy",
                r#"->import:{->cfg:{->path:"settings"}};->build:{->entry:"main.mwy"}"#,
            ),
            ("settings/mod.mwy", input),
        ],
    );
    for profile in ["debug", "release"] {
        let run = command(&tree.path, &["run", "--profile", profile]);
        assert!(run.status.success(), "{run:?}");
        assert_eq!(run.stdout, b"2\n8\n0\n9\n2\n");
    }
    fs::write(&tree.source, r#"m:@"cfg";wrong<uint8[2]>:m.v"#).unwrap();
    rejects(&tree.path, &["check"], "E207", &tree.source);
}

#[test]
pub(crate) fn helper_collection_operations_snapshot_receivers_before_argument_effects() {
    let helpers = r#"
        append<int32>:(){
            a<int32[3]>:=[1]
            b:a.add({a=[2,3];->9})
            ->a[2]+b[1]+b[2]
        }
        item<int32>:(n<int32>){
            a<int32[3]>:=[1,2]
            x:a[{a=[];->n}]
            ->x
        }
        length<usize>:(full<boolean>, divisor<int32>){
            a<int32[2]>:=[1]
            |full|a=a.add(2)
            ->a.add(9/divisor).size()
        }
        bytes<usize>:(text<string>){->text.size()}
    "#;
    let results = r#"a:append();b:item(2);c:length(false,3);d:bytes("é🐈")
        ->export:{->a:a;->b:b;->c:c;->d:d}"#;
    let tree = case(
        r#"m:@"cfg";d:@"debug";d.print(m.a);d.print(m.b);d.print(m.c);d.print(m.d)"#,
        &[
            (
                "mod.mwy",
                r#"->import:{->cfg:{->path:"settings"}};->build:{->entry:"main.mwy"}"#,
            ),
            ("settings/mod.mwy", &format!("{helpers}{results}")),
        ],
    );
    for profile in ["debug", "release"] {
        let run = command(&tree.path, &["run", "--profile", profile]);
        assert!(run.status.success(), "{run:?}");
        assert_eq!(run.stdout, b"13\n2\n2\n6\n");
    }
    let path = tree.path.join("settings/mod.mwy");
    for (call, code, site) in [
        ("item(0)", "E101", "{a=[];->n}"),
        ("item(3)", "E101", "{a=[];->n}"),
        ("length(true,3)", "E103", "a.add(9/divisor)"),
        ("length(true,0)", "E107", "9/divisor"),
    ] {
        fs::write(&path, format!("{helpers}result:{call};->export:{{}}")).unwrap();
        let err = rejects(&tree.path, &["deps", "resolve"], code, &path);
        assert!(
            err.contains(&format!("\"start\":{},", helpers.find(site).unwrap())),
            "{err}"
        );
    }
}

#[test]
pub(crate) fn list_arguments_apply_context_to_literals_and_preserve_bound_shapes() {
    let helpers = r#"
        second<uint8>:(xs<uint8[2]>){->xs[2]}
        count<usize>:(xs<int32[4]>){->xs.size()}
        read<uint8>:(rows<uint8[2][2]>){->rows[2][1]}
        cap:3
        file<string>:(paths<string[cap]>){->paths[1]}
    "#;
    let values = r#"
        n<uint8>:3;inputs:[n,255];paths<string[cap]>:["entry.mwy"]
        a:second(inputs);b:second([7,8]);c:count([]);d:read([[4,5],[9]]);e:file(paths)
        ->export:{->a:a;->b:b;->c:c;->d:d;->e:e}
    "#;
    let tree = case(
        r#"m:@"cfg";d:@"debug";d.print(m.a);d.print(m.b);d.print(m.c);d.print(m.d);d.print(m.e)"#,
        &[
            (
                "mod.mwy",
                r#"->import:{->cfg:{->path:"settings"}};->build:{->entry:"main.mwy"}"#,
            ),
            ("settings/mod.mwy", &format!("{helpers}{values}")),
        ],
    );
    for profile in ["debug", "release"] {
        let run = command(&tree.path, &["run", "--profile", profile]);
        assert!(run.status.success(), "{run:?}");
        assert_eq!(run.stdout, b"255\n8\n0\n9\nentry.mwy\n");
    }
    let path = tree.path.join("settings/mod.mwy");
    for (actual, code) in [
        ("x:[1,2];v:second(x)", "E212"),
        ("x<uint8[3]>:[1,2];v:second(x)", "E212"),
        ("v:second([1,256])", "E216"),
        ("v:second([1,2,3])", "E103"),
        ("v:second([1])", "E101"),
        (r#"v:second([1,"bad"])"#, "E212"),
    ] {
        fs::write(&path, format!("{helpers}{actual};->export:{{}}")).unwrap();
        rejects(&tree.path, &["check"], code, &path);
    }
}

#[test]
pub(crate) fn record_arguments_match_named_fields_and_keep_bound_types() {
    let declarations = r#"first<uint8>:(row<{n<uint8>}>){->row.n}
        add<int32>:(row<{a<int32>;b<int32>}>){->row.a+row.b}
        nested<uint8>:(row<{part<{items<uint8[4]>}>}>){->row.part.items[2]}
        make:(n<uint8>){->n:n}
        from_list<uint8>:(rows<{n<uint8>}[4]>){->rows[1].n}"#;
    let expressions = r#"
        row<{n<uint8>}>:{->n:255};a:first(row);b:add({->b:7;->a:9})
        c:nested({->part:{->items:[254,255]}});d:first(make(5));e:from_list([{->n:6}])
        ->export:{->a:a;->b:b;->c:c;->d:d;->e:e}"#;
    let tree = case(
        r#"m:@"cfg";d:@"debug";d.print(m.a);d.print(m.b);d.print(m.c);d.print(m.d);d.print(m.e)"#,
        &[
            (
                "mod.mwy",
                r#"->import:{->cfg:{->path:"settings"}};->build:{->entry:"main.mwy"}"#,
            ),
            ("settings/mod.mwy", &format!("{declarations}{expressions}")),
        ],
    );
    for profile in ["debug", "release"] {
        let run = command(&tree.path, &["run", "--profile", profile]);
        assert!(run.status.success(), "{run:?}");
        assert_eq!(run.stdout, b"255\n16\n255\n5\n6\n");
    }
    let path = tree.path.join("settings/mod.mwy");
    for (body, code, site) in [
        ("x:first({})", "E204", "{}"),
        ("x:first({->other:2})", "E212", "->other"),
        ("x:first({->n:300})", "E216", "300"),
        (r#"x:first({->n:"wrong"})"#, "E212", r#""wrong""#),
        ("bad:{->n:1};x:first(bad)", "E212", "bad"),
        ("x:nested({->part:{->items:[256]}})", "E216", "256"),
    ] {
        let source = format!("{declarations};{body}");
        fs::write(&path, &source).unwrap();
        let error = rejects(&tree.path, &["deps", "resolve"], code, &path);
        assert!(
            error.contains(&format!("\"start\":{},", source.rfind(site).unwrap())),
            "{error}"
        );
    }
}

#[test]
pub(crate) fn computed_export_calls_remain_package_local_and_keep_their_source_spans() {
    let source = |base| {
        format!(
            r#"#é#
        base<uint8>:{base}
        add<uint8>:(n<uint8>){{->n+base}}
        alias:add
        make:(n<uint8>){{->value:n}}
        values<uint8[4]>:(n<uint8>){{->[n,base]}}
        ->export:{{
            ->a:alias(add(3))
            ->b:make(4).value
            ->c:values(7).size()
            ->d:values(6)[2]
            ->row:make(9)
        }}"#
        )
    };
    let tree = case(
        r#"a:@"left";b:@"right";d:@"debug"
            d.print(a.a);d.print(b.a);d.print(b.b);d.print(a.c);d.print(b.d);d.print(a.row.value)"#,
        &[
            (
                "mod.mwy",
                r#"->import:{->left:{->path:"left"};->right:{->path:"right"}};->build:{->entry:"main.mwy"}"#,
            ),
            ("left/mod.mwy", &source(1)),
            ("right/mod.mwy", &source(2)),
        ],
    );
    for profile in ["debug", "release"] {
        let ran = command(&tree.path, &["run", "--profile", profile]);
        assert!(ran.status.success(), "{ran:?}");
        assert_eq!(ran.stdout, b"5\n7\n4\n2\n2\n9\n");
    }
    let path = tree.path.join("right/mod.mwy");
    for (replacement, code, site) in [
        ("->a<int32>:alias(add(3))", "E207", "alias(add(3))"),
        ("->a:alias(add(255))", "E107", "n+base"),
    ] {
        let src = source(2).replace("->a:alias(add(3))", replacement);
        fs::write(&path, &src).unwrap();
        let err = rejects(&tree.path, &["check"], code, &path);
        assert!(
            err.contains(&format!("\"start\":{},", src.find(site).unwrap())),
            "{err}"
        );
    }
}

#[test]
pub(crate) fn local_export_inputs_use_lexical_type_aliases_before_helper_calls() {
    let declarations = r#"
        inc<uint8>:(n<uint8>){->n+1}
        next<int32>:(n<int32>){->n+1}
        negate<boolean>:(b<boolean>){-> !b}
    "#;
    let body = r#"
        ->export:{
            <Small>:<uint8>
            x<Small>:250+2
            first:inc(x)
            <uint8>:<int32>
            y<uint8>:300
            ->small:inc(first)
            ->wide:next(y)
            enabled<boolean>:1<2
            ->disabled:negate(enabled)
        }"#;
    let tree = case(
        r#"m:@"cfg";d:@"debug";small<uint8>:m.small;wide<int32>:m.wide
           d.print(small);d.print(wide);d.print(m.disabled)"#,
        &[
            (
                "mod.mwy",
                r#"->import:{->cfg:{->path:"settings"}};->build:{->entry:"main.mwy"}"#,
            ),
            ("settings/mod.mwy", &format!("{declarations}{body}")),
        ],
    );
    for profile in ["debug", "release"] {
        let run = command(&tree.path, &["run", "--profile", profile]);
        assert!(run.status.success(), "{run:?}");
        assert_eq!(run.stdout, b"254\n301\nfalse\n");
    }
    let path = tree.path.join("settings/mod.mwy");
    for (replacement, code) in [
        ("x<Small>:256", "E216"),
        ("x<Small>:255+1", "E107"),
        ("x<int32>:252", "E212"),
    ] {
        let input = body.replace("x<Small>:250+2", replacement);
        fs::write(&path, format!("{declarations}{input}")).unwrap();
        rejects(&tree.path, &["check"], code, &path);
    }
}

#[test]
pub(crate) fn runtime_calls_use_private_helpers_in_their_own_definition_scope() {
    let package = |base| {
        format!(
            r#"#é#
        base:{base}
        inc<int32>:(n<int32>){{->n+base+1}}
        alias:inc
        twice<int32>:(n<int32>){{->alias(alias(n))}}
        positive<boolean>:(n<int32>){{->n>0}}
        unused<int32>:(){{->0}}
        1:90
        ->export:{{
            direct:alias
            ->constant:direct(3)
            ->ready:true||positive(0)
            ->call<int32>:(base<int32>){{->twice(base)}}
            ->forward<(int32)->int32>:inc
            ->shadow<int32>:(inc<int32>){{->inc}}
        }}"#
        )
    };
    let tree = case(
        r#"d:@"debug";a:@"left";b:@"right"
           d.print(a.constant);d.print(b.constant);d.print(a.ready)
           d.print(a.call(5));d.print(b.call(5));d.print(b.forward(8));d.print(a.shadow(42))"#,
        &[
            (
                "mod.mwy",
                r#"->import:{->left:{->path:"a"};->right:{->path:"b"}};->build:{->entry:"main.mwy"}"#,
            ),
            ("a/mod.mwy", &package(2)),
            ("b/mod.mwy", &package(4)),
        ],
    );
    let deps = command(&tree.path, &["deps", "resolve"]);
    assert!(deps.status.success() && deps.stdout.is_empty(), "{deps:?}");
    for profile in ["debug", "release"] {
        let run = command(&tree.path, &["run", "--profile", profile]);
        assert!(run.status.success(), "{run:?}");
        assert_eq!(run.stdout, b"6\n8\ntrue\n11\n15\n13\n42\n");
    }

    for private in ["inc", "alias", "twice", "positive", "unused", "direct"] {
        fs::write(&tree.source, format!(r#"m:@"left";m.{private}(2)"#)).unwrap();
        rejects(&tree.path, &["check"], "E201", &tree.source);
    }
    let path = tree.path.join("b/mod.mwy");
    let before = fs::read(tree.path.join("mod.lock")).unwrap();
    let src = package(4).replace("twice(base)", "twice(false)");
    fs::write(&path, &src).unwrap();
    let err = rejects(&tree.path, &["deps", "update"], "E212", &path);
    assert!(
        err.contains(&format!("\"start\":{},", src.find("false").unwrap())),
        "{err}"
    );
    assert_eq!(fs::read(tree.path.join("mod.lock")).unwrap(), before);
}
