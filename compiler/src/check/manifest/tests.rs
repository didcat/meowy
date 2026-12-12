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
        matches!(build["profile"].kind.as_ref(), Kind::Scalar(Constant::String(s)) if s == "debug")
    );
    let Kind::List(items) = build["native"].kind.as_ref() else {
        panic!()
    };
    assert!(matches!(items[0].kind.as_ref(), Kind::Scalar(Constant::String(s)) if s == "cat.mwy"));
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
    assert!(matches!(fields["export"].kind.as_ref(), Kind::Facade));
    assert!(
        fields["import"]
            .fields("import")
            .unwrap()
            .contains_key("aliases")
    );
}
