use super::*;

pub(super) fn evaluate_source(source: &str) -> Result<Fields> {
    evaluate(&crate::parser::parse(source).unwrap()).map(|(fields, _)| fields)
}

#[test]
pub(super) fn lexical_inputs_and_numeric_roots_use_ordinary_shadowing() {
    let source = r#"true:"debug";10:{->4:"cat.mwy"};->build:{->entry:10.4;->profile:(true);->native:[entry]}"#;
    let fields = evaluate_source(source).unwrap();
    let build = fields["build"].fields("build").unwrap();
    assert!(
        matches!(build["profile"].kind.as_ref(), Kind::Scalar(Constant::String(s), _) if s == "debug")
    );
    let Kind::List(list) = build["native"].kind.as_ref() else {
        panic!()
    };
    assert!(
        matches!(list.items[0].kind.as_ref(), Kind::Scalar(Constant::String(s), _) if s == "cat.mwy")
    );
    let span = build["entry"].span;
    assert_eq!(&source[span.start..span.end], "->entry:10.4");
}

#[test]
pub(super) fn rejects_invalid_configuration_and_effects_in_the_manifest() {
    for source in [
        "->version:1",
        "->build:1",
        "->build:{};->build:{}",
        "->1",
        "->lsp:{->version:1;->version:1}",
        "->test:={}",
        r#"d:@"debug";d.print("no")"#,
        r#"d:@"debug";f:d.print;f("no")"#,
        r#"->build:{->entry:@"env".snapshot(null)}"#,
        r#"t:@"time";now:t.now;now()"#,
    ] {
        let err = evaluate_source(source).err().unwrap();
        assert_eq!(err.code, "E505", "{source}: {err:?}");
        assert!(err.span.end > err.span.start, "{source}");
    }
}

#[test]
pub(super) fn shares_one_budget_for_all_nested_record_and_list_copies() {
    for (seed, counter) in [
        ("1", "aggregate slots"),
        (
            r#""abcdefghijklmnopqrstuvwxyz0123456789""#,
            "aggregate slots",
        ),
        (&format!("\"{}\"", "é🐈".repeat(32)), "text bytes"),
    ] {
        let mut source = format!("x0:{seed};");
        for n in 0..22 {
            source.push_str(&format!("x{}:{{->a:[x{n},x{n}]}};", n + 1));
        }
        let block = crate::parser::parse(&source).unwrap();
        let err = evaluate(&block).err().unwrap();
        assert_eq!((err.code, err.span), ("E220", block.span));
        assert!(err.message.contains(counter), "{}", err.message);
    }
}

#[test]
pub(super) fn defers_facade_resolution_until_alias_configuration_is_known() {
    let source = r#"->export:{->api:@"wire/main.mwy"};->import:{->aliases:{->wire:"codec"}}"#;
    let fields = evaluate_source(source).unwrap();
    let Kind::Facade(facade) = fields["export"].kind.as_ref() else {
        panic!("missing export scope");
    };
    assert!(facade.outer.is_empty());
    assert!(facade.calls.is_empty());
    assert!(
        fields["import"]
            .fields("import")
            .unwrap()
            .contains_key("aliases")
    );
}

#[test]
pub(super) fn facade_imports_defer_identity_without_deferring_configuration_effects() {
    evaluate_source(
        r#"->export:({
        lib:@"wire/items.mwy";->api:lib;-><Item>:<lib.Item>
        ->inc<(int32)->int32>:lib.inc;->label:"items"
    });->import:{->aliases:{->wire:"src"}}"#,
    )
    .unwrap();
    for expr in [
        r#"@"debug".print("forbidden")"#,
        r#"d:@"debug";output:d.print;output("forbidden")"#,
        r#"->anything:{->file:@"fs".read_all("a",null,1)}"#,
        r#"->child:@"process".spawn(null,null)"#,
    ] {
        let source = format!("->export:{{{expr}}}");
        let error = evaluate_source(&source).err().unwrap();
        assert_eq!(error.code, "E505", "{source}: {error:?}");
        assert!(error.message.contains("forbidden"), "{error:?}");
    }
    assert_eq!(
        evaluate_source(r#"->export:{m:@"./items.mwy";->x:m.value()}"#)
            .err()
            .unwrap()
            .code,
        "B001"
    );
    assert_eq!(evaluate_source("->export:42").err().unwrap().code, "E505");
}

#[test]
pub(super) fn facade_scope_shares_only_preceding_bindings_and_configuration() {
    let fields = evaluate_source(
        r#"root:{->label:"initial"};copy:root;->build:{->entry:"main.mwy"}
           ->export:{root:"inner";->label:root};later:1;->test:{->version:1}"#,
    )
    .unwrap();
    assert!(!fields.contains_key("root"));
    let Kind::Facade(facade) = fields["export"].kind.as_ref() else {
        panic!("missing export scope");
    };
    let outer = &facade.outer;
    assert_eq!(
        outer.keys().map(String::as_str).collect::<Vec<_>>(),
        ["build", "copy", "root"]
    );
    assert!(Arc::ptr_eq(&outer["copy"].kind, &outer["root"].kind));
    assert!(Arc::ptr_eq(&outer["build"].kind, &fields["build"].kind));
    let label = &outer["root"].fields("root").unwrap()["label"];
    assert_eq!(label.text("label").unwrap(), "initial");
    assert_eq!((fields["export"].slots, fields["export"].bytes), (0, 0));
}

#[test]
pub(super) fn an_index_copies_only_the_selected_output_and_shares_the_manifest_budget() {
    use crate::check::required::{MAX_SLOTS, MAX_TEXT};

    for (output, slots) in [("rows[1]", 5), ("rows[1].label", 4)] {
        let src = format!(r#"rows:[{{->label:"é"}}];->export:{{->value:{output}}}"#);
        let block = crate::parser::parse(&src).unwrap();
        for (space, bytes, failure) in [
            (slots, 4, None),
            (slots - 1, 4, Some("aggregate slots")),
            (slots, 3, Some("text bytes")),
        ] {
            let mut eval = Evaluation::new(block.span);
            eval.budget.slots = MAX_SLOTS - space;
            eval.budget.text = MAX_TEXT - bytes;
            let result = eval.record(&block);
            if let Some(counter) = failure {
                let err = result.err().unwrap();
                assert_eq!((err.code, err.span), ("E220", block.span));
                assert!(err.message.contains(counter), "{err:?}");
            } else {
                result.unwrap();
                assert_eq!((eval.budget.slots, eval.budget.text), (MAX_SLOTS, MAX_TEXT));
            }
        }
    }
}

#[test]
pub(super) fn typed_numeric_nodes_keep_their_width_across_projections_and_aliases() {
    let width = Type::Int {
        bits: 64,
        signed: false,
    };
    let count = Node::new(
        Kind::Scalar(Constant::Int(3), Some(width.clone())),
        Span::default(),
    );
    assert_eq!(count.integer("count", 1, 3).unwrap(), 3);
    let record = Node::new(
        Kind::Fields(Fields::from([("count".into(), count.clone())])),
        Span::default(),
    );
    let mut checker = Checker::new();
    checker.scopes.push(scope(&Fields::from([
        ("config".into(), record),
        ("n".into(), count),
    ])));
    let source = crate::parser::parse("n;config.count").unwrap();
    for stmt in &source.stmts {
        let StmtKind::Expr(value) = &stmt.kind else {
            panic!("expected projection")
        };
        let resolved = checker.symbol(value).unwrap().unwrap();
        assert!(matches!(
            resolved,
            Value::Static { value: Constant::Int(3), ty } if ty == width
        ));
    }
}

#[test]
pub(super) fn size_reads_the_receiver_once_without_materializing_a_second_copy() {
    let block = crate::parser::parse(r#"text:"é🐈";n:text.size();->build:{->jobs:n}"#).unwrap();
    let mut eval = Evaluation::new(block.span);
    let fields = eval.record(&block).unwrap();
    let jobs = &fields["build"].fields("build").unwrap()["jobs"];
    assert_eq!(jobs.integer("jobs", 1, 10).unwrap(), 6);
    assert_eq!(
        (eval.budget.steps, eval.budget.text, eval.budget.slots),
        (10, 6, 2)
    );
    let Kind::Scalar(_, Some(ty)) = jobs.kind.as_ref() else {
        panic!("missing size width");
    };
    assert_eq!(ty, &Checker::primitive("usize").unwrap());
}

#[test]
pub(super) fn scalar_annotations_check_the_original_expression_and_charge_type_nodes() {
    for (src, code, site) in [
        ("n<int8>:-(128)", "E216", "128"),
        ("n<int8>:128", "E216", "128"),
        ("n<uint8>:-1", "E222", "-1"),
        ("n<int8>:-128;x:-n", "E107", "-n"),
        ("n:1;copy<uint8>:n", "E207", "n"),
        ("n<boolean>:1", "E207", "1"),
        ("n<float32>:1e52", "E216", "1e52"),
        ("n<Other>:1", "E202", "<Other>"),
        ("->export<int32>:1", "E505", "->export<int32>:1"),
    ] {
        let err = evaluate_source(src).err().unwrap();
        assert_eq!(err.code, code, "{src}: {err:?}");
        assert_eq!(&src[err.span.start..err.span.end], site, "{src}");
    }

    let block = crate::parser::parse("x<int8>:-128;copy<int8>:x").unwrap();
    let mut eval = Evaluation::new(block.span);
    eval.record(&block).unwrap();
    assert_eq!((eval.budget.steps, eval.budget.types), (7, 2));
}

#[test]
pub(super) fn scalar_operators_share_literal_context_and_original_failure_codes() {
    let source = r#"jobs<uint8>:3;extra:2*jobs+1;label:"cat";1<uint8>:2
        ->build:{->jobs:extra-1}
        ->test:{->version:01;->fail_fast:!(extra<jobs);->allow_empty:label<"cats"}"#;
    let fields = evaluate_source(source).unwrap();
    let build = fields["build"].fields("build").unwrap();
    assert_eq!(build["jobs"].integer("jobs", 1, 255).unwrap(), 5);
    let test = fields["test"].fields("test").unwrap();
    assert!(test["fail_fast"].boolean("fail_fast").unwrap());
    assert!(test["allow_empty"].boolean("allow_empty").unwrap());
    for (source, code, site) in [
        ("x<uint8>:255;y:x+1", "E107", "x+1"),
        ("x<uint8>:1;y:256+x", "E216", "256"),
        ("x<uint8>:1;y<int8>:2;n:x+y", "E213", "x+y"),
        ("x<uint8>:7;1:2;n:x-1", "E213", "x-1"),
        ("x:1/(4-4)", "E107", "1/(4-4)"),
        ("x<int8>:-128;y:x/(-1)", "E107", "x/(-1)"),
        ("x:!3", "E222", "!3"),
        (
            r#"d:@"debug";n:4+d.print("bad")"#,
            "E505",
            r#"d.print("bad")"#,
        ),
    ] {
        let err = evaluate_source(source).err().unwrap();
        assert_eq!(err.code, code, "{source}: {err:?}");
        assert_eq!(&source[err.span.start..err.span.end], site, "{source}");
    }
}

#[test]
pub(super) fn short_circuiting_preserves_operand_checks_and_charges_only_evaluated_nodes() {
    use crate::check::required::{MAX_SLOTS, MAX_STEPS, MAX_TEXT};

    for expr in [
        "false&&3/0>0",
        "true||[3,4][0]==0",
        r#"true||"cat".size()==3"#,
        "false&&(true||false)",
    ] {
        let block = crate::parser::parse(&format!("flag:{expr}")).unwrap();
        let mut eval = Evaluation::new(block.span);
        eval.budget.steps = MAX_STEPS - 3;
        eval.budget.slots = MAX_SLOTS;
        eval.budget.text = MAX_TEXT;
        eval.record(&block).unwrap();
        assert_eq!(eval.budget.steps, MAX_STEPS);
        assert_eq!(eval.checker.reach, crate::flow::TRUE);
        assert_eq!(eval.checker.manifest_mode, Mode::Runtime);
    }
    for (source, code) in [
        ("flag:true&&3/0>0", "E107"),
        ("flag:false||[3,4][0]==0", "E101"),
        ("flag:false&&missing", "E201"),
        ("flag:true||1", "E222"),
        ("flag:true||(false&&missing)", "E201"),
        (r#"e:@"env";f:e.snapshot;flag:true||f(null)"#, "E505"),
        (r#"v:{->clock:@"time".now};flag:false&&v.clock()"#, "E505"),
        (r#"flag:true||@"process".arguments(null)"#, "E505"),
        (r#"flag:false&&@"debug".panic("bad")"#, "E505"),
    ] {
        let error = evaluate_source(source).err().unwrap();
        assert_eq!(error.code, code, "{source}: {error:?}");
    }
}

#[test]
pub(super) fn failed_manifest_scopes_leave_no_names_or_export_mode_for_the_caller() {
    let block = crate::parser::parse("outer:2;->export:{inner:1;->v:absent}").unwrap();
    let mut eval = Evaluation::new(block.span);
    let depth = eval.checker.scopes.len();
    let err = eval.record(&block).err().unwrap();
    assert_eq!(err.code, "E201");
    assert!(!eval.facade && eval.scopes.is_empty());
    assert_eq!(eval.checker.scopes.len(), depth);
    assert!(eval.checker.value("outer", block.span).is_err());
    assert!(eval.checker.value("inner", block.span).is_err());
    assert!(eval.budget.steps > 0);
}

#[test]
pub(super) fn required_contexts_check_nested_effects_without_restricting_runtime_exports() {
    let mut checker = Checker::new();
    for (mode, root, function) in [
        (Mode::Runtime, false, false),
        (Mode::Facade, true, false),
        (Mode::Required, true, true),
    ] {
        checker.manifest_mode = mode;
        checker.owner = 0;
        assert_eq!(checker.checking_manifest(), root);
        checker.owner = 1;
        assert_eq!(checker.checking_manifest(), function);
    }
    let src = r#"skip:true||({f<boolean>:(){@"debug".print("bad");->true};->false})"#;
    let error = evaluate_source(src).err().unwrap();
    assert_eq!(error.code, "E505");
    assert!(error.message.contains("debug.print"));
}

#[test]
pub(super) fn helper_declarations_use_lexical_inputs_and_validate_every_body() {
    for source in [
        "n<uint8>:3;f<uint8>:(x<uint8>){->x+n};copy:f;g:(){->copy(4)}",
        "f<int32>:(n<int32>)'out{|n==0|{'out->0;'out.leave()};->f(n-1)}",
        "base:1;f<int32>:(base<int32>){v:=base;v=v+1;->v}",
        r#"clock:@"time";f<int32>:(clock<int32>){->clock+2}"#,
    ] {
        evaluate_source(source).unwrap_or_else(|err| panic!("{source}: {err:?}"));
    }
    for (source, code) in [
        ("f<int32>:(){->missing};missing:5", "E201"),
        ("f:(n<int32>,n<int32>){->n}", "E203"),
        ("f<int32>:(){->true}", "E207"),
        ("f<int32>:(v<int32>){->v};g:(){->f(false)}", "E212"),
        (r#"f<null>:(){@"time".now()}"#, "E505"),
        (r#"e:@"env";f<null>:(){op:e.snapshot;op(null)}"#, "E505"),
        (r#"f<null>:(){d:@"debug";|false|d.print(7)}"#, "E505"),
        (
            r#"f<null>:(){p:@"process";args:p.arguments;args(null)}"#,
            "E505",
        ),
    ] {
        let error = evaluate_source(source).err().unwrap();
        assert_eq!(error.code, code, "{source}: {error:?}");
    }
}

#[test]
pub(super) fn helper_signatures_charge_the_shared_type_budget() {
    use crate::check::required::MAX_TYPES;

    let block = crate::parser::parse("a<int32>:1;f<int32>:(x<int32>){->x+a}").unwrap();
    for remaining in [2, 3] {
        let mut eval = Evaluation::new(block.span);
        eval.budget.types = MAX_TYPES - remaining;
        let result = eval.record(&block);
        assert_eq!(eval.checker.manifest_mode, Mode::Runtime);
        assert!(eval.checker.type_work.is_none());
        if remaining == 3 {
            result.unwrap();
            assert_eq!(eval.budget.types, MAX_TYPES);
            assert_eq!(eval.checker.functions.len(), 1);
        } else {
            let err = result.err().unwrap();
            assert_eq!((err.code, err.span), ("E220", block.span));
            assert!(err.message.contains("type nodes"));
        }
    }
}

#[test]
pub(super) fn helper_execution_reuses_root_budgets_and_unwinds_failed_calls() {
    use crate::check::required::{MAX_CALLS, MAX_STEPS};

    let block = crate::parser::parse("f<int32>:(x<int32>){->x};n:f(2)").unwrap();
    for (remaining, active, limit) in [
        (11, MAX_CALLS - 1, None),
        (10, 0, Some("evaluation steps")),
        (11, MAX_CALLS, Some("active source-helper calls")),
    ] {
        let mut eval = Evaluation::new(block.span);
        eval.budget.steps = MAX_STEPS - remaining;
        eval.budget.calls.resize(active, Span::new(1, 2));
        let result = eval.record(&block);
        assert_eq!(eval.budget.calls.len(), active);
        assert!(eval.checker.functions[0].is_some());
        if let Some(counter) = limit {
            let err = result.err().unwrap();
            assert_eq!((err.code, err.span), ("E220", block.span));
            assert!(err.message.contains(counter), "{err:?}");
            assert_eq!(eval.budget.charge(0, 0).unwrap_err().message, err.message);
        } else {
            result.unwrap();
            assert_eq!((eval.budget.steps, eval.budget.slots), (MAX_STEPS, 1));
        }
    }
}

#[test]
pub(super) fn record_helpers_charge_source_fields_once_and_keep_mutable_scratch_local() {
    let block = crate::parser::parse("f:(n<int32>){->answer:n};r:f(7)").unwrap();
    let mut eval = Evaluation::new(block.span);
    eval.record(&block).unwrap();
    assert_eq!(
        (eval.budget.steps, eval.budget.types, eval.budget.slots),
        (10, 1, 1)
    );

    let scratch = "make:(n<int32>){->jobs:=n;jobs=jobs+1};scratch:make(5);";
    let fields = evaluate_source(&format!("{scratch}->build:{{->jobs:scratch.jobs}}")).unwrap();
    let jobs = &fields["build"].fields("build").unwrap()["jobs"];
    assert_eq!(jobs.integer("jobs", 1, 10).unwrap(), 6);
    for usage in [
        "->build:scratch",
        "->build:make(4)",
        "x:{->nested:scratch};->build:x",
        "->export:{->data:scratch}",
        "read<int32>:(){->scratch.jobs}",
    ] {
        let err = evaluate_source(&format!("{scratch}{usage}")).err().unwrap();
        assert_eq!(err.code, "E505", "{usage}: {err:?}");
        assert!(err.message.contains("mutable"), "{err:?}");
    }
}

#[test]
pub(super) fn helper_index_materializes_only_copied_text_and_the_initialized_slots() {
    for (ty, expression, bytes) in [("string", "v[n]", 13), ("usize", "v[n].size()", 7)] {
        let source =
            format!(r#"f<{ty}>:(n<int32>){{v<string[4]>:["a","é🐈"];->{expression}}};x:f(2)"#);
        let block = crate::parser::parse(&source).unwrap();
        let mut eval = Evaluation::new(block.span);
        eval.record(&block).unwrap();
        assert_eq!((eval.budget.text, eval.budget.slots), (bytes, 3));
    }
}

#[test]
pub(super) fn list_arguments_charge_initialized_slots_and_utf8_copies_only() {
    for (args, slots, bytes) in [
        (r#"n:count(["é","🐈"])"#, 3, 6),
        (r#"list<string[8]>:["é","🐈"];n:count(list)"#, 5, 12),
        ("n:count([])", 1, 0),
    ] {
        let source = format!("count<usize>:(items<string[8]>){{->items.size()}};{args}");
        let block = crate::parser::parse(&source).unwrap();
        let mut eval = Evaluation::new(block.span);
        eval.record(&block).unwrap();
        assert_eq!(
            (eval.budget.slots, eval.budget.text),
            (slots, bytes),
            "{source}"
        );
    }
}
