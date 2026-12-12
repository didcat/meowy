use super::*;

#[test]
pub(crate) fn nested_closers_keep_original_task_tokens_on_backtracking() {
    let mut parser = Parser::new(lexer::lex(">>work()").unwrap());
    let start = parser.pos;
    parser.type_close().unwrap();
    assert_eq!(parser.end(), 1);
    assert_eq!(parser.token().span, Span::new(1, 2));
    parser.type_close().unwrap();
    assert_eq!(parser.end(), 2);
    assert!(parser.at("work"));
    parser.pos = start;
    let expr = parser.expr(0, false).unwrap();
    assert!(matches!(expr.kind, ExprKind::Unary { op, .. } if op == ">>"));
    assert_eq!(expr.span, Span::new(0, 8));
    assert_eq!(parser.marks[0], (TokenKind::Symbol, Span::new(0, 2)));
    assert_eq!(parser.marks[1], (TokenKind::Name, Span::new(2, 6)));
    assert!(parser.eof());
    assert!(parse("x:> >work()").is_err());
}

#[test]
pub(crate) fn nested_type_applications_preserve_inner_and_outer_spans() {
    let source = "row<types.Row<Pair<uint8>,Box<Pair<&int8,uint16[3]>>>>:v";
    let block = parse_documented_at(source, 80).unwrap().block;
    let StmtKind::Bind { ty: Some(ty), .. } = &block.stmts[0].kind else {
        panic!()
    };
    let slice = |ty: &TypeExpr| &source[ty.span.start - 80..ty.span.end - 80];
    let TypeKind::Apply { name, args } = &ty.kind else {
        panic!()
    };
    assert_eq!(name, "types.Row");
    assert_eq!(
        slice(ty),
        "<types.Row<Pair<uint8>,Box<Pair<&int8,uint16[3]>>>>"
    );
    assert_eq!(slice(&args[0]), "Pair<uint8>");
    assert_eq!(slice(&args[1]), "Box<Pair<&int8,uint16[3]>>");
    let TypeKind::Apply { args, .. } = &args[1].kind else {
        panic!()
    };
    assert_eq!(slice(&args[0]), "Pair<&int8,uint16[3]>");
}

#[test]
pub(crate) fn generic_type_arguments_work_in_expressions_and_documented_fields() {
    for source in [
        "<A>:<Pair<\nuint8,\nint8\n> >",
        "<A>:<Map<string,Pair<uint32,boolean>>[3]>",
        "<A>:<Box<{#| field |#x<int8>}>>",
        "<A>:<Box<(int32)->uint8>>",
        "<A>:<Choice<10,2cats>>",
        "x:f<Pair<int32>,Box<uint8>>(v)",
        "x:f<Box<Box<uint8>>>(v)",
        "x:row~<Pair<uint8>>",
        "x:row<Pair<uint8>><null>",
        "x:row<Pair<uint8>> == true",
        "x:1 < a && b > 2",
    ] {
        parse(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
    }
    assert!(matches!(
        value("x:f<Box<uint8>>(v)").kind,
        ExprKind::Call { .. }
    ));
    assert!(matches!(
        value("x:row<Box<uint8>>").kind,
        ExprKind::Ascribe {
            predicate: true,
            ..
        }
    ));
    for source in [
        "<A>:<Box<>>",
        "<A>:<Box<:T>>",
        "<A>:<Box<T,>>",
        "<A>:<Box<T>",
    ] {
        assert!(parse(source).is_err(), "{source}");
    }
    let deep = format!("<A>:<{}int8{}>", "Box<".repeat(70), ">".repeat(70));
    assert_eq!(parse(&deep).unwrap_err()[0].code, "B001");
}

#[test]
pub(crate) fn generic_aliases_preserve_order_visibility_and_parameter_spans() {
    for (head, names) in [
        ("Pair<:T>", vec!["T"]),
        ("D<:K,:V,:Y,:Z>", vec!["K", "V", "Y", "Z"]),
        ("D < :K,\n :V, :Y, :Z > ", vec!["K", "V", "Y", "Z"]),
        ("2D<:1,:2cat>", vec!["1", "2cat"]),
    ] {
        for prefix in ["", "->"] {
            let source = format!("#é#\n{prefix}<{head}>:<int32>");
            let parsed = parse_documented_at(&source, 100).unwrap();
            let stmt = &parsed.block.stmts[0];
            let StmtKind::TypeAlias {
                name,
                params,
                ty,
                exported,
            } = &stmt.kind
            else {
                panic!()
            };
            assert_eq!(name, head.split('<').next().unwrap().trim());
            assert_eq!(*exported, !prefix.is_empty());
            assert_eq!(params.len(), names.len());
            for (param, expected) in params.iter().zip(&names) {
                assert_eq!(&param.name, expected);
                assert_eq!(
                    &source[param.span.start - 100..param.span.end - 100],
                    *expected
                );
            }
            assert_eq!(ty.span.end, 100 + source.len());
            assert_eq!(stmt.span, Span::new(105, 100 + source.len()));
        }
    }
}

#[test]
pub(crate) fn generic_aliases_require_marked_parameters_and_two_closing_brackets() {
    for (source, code) in [
        ("<A<T>>:<int8>", "E004"),
        ("<A<:T,U>>:<int8>", "E004"),
        ("<A<:T,>>:<int8>", "E004"),
        ("<A<:T>:<int8>", "E002"),
        ("<A<:T:memory.Copy &>>:<int8>", "E004"),
        ("f<:T:memory.Copy && tasks.Send>:(x<T>){->x}", "E004"),
        ("f<:T:&memory.Copy>:(x<T>){->x}", "E004"),
        ("f<:T:>:(x<T>){->x}", "E004"),
    ] {
        assert_eq!(parse(source).unwrap_err()[0].code, code, "{source}");
    }
    let params = (0..64)
        .map(|i| format!(":T{i}"))
        .collect::<Vec<_>>()
        .join(",");
    parse(&format!("<A<{params}>>:<int8>")).unwrap();
    assert_eq!(
        parse(&format!("<A<{params},:Extra>>:<int8>")).unwrap_err()[0].code,
        "B001"
    );
    assert!(matches!(value("x:>>work()").kind, ExprKind::Unary { op, .. } if op == ">>"));
}

#[test]
pub(crate) fn generic_requirements_retain_binder_boundaries_and_individual_spans() {
    let source = r#"
-> <Env<:K : memory.Copy &
    tasks.Send, :V : tasks.Sync, :Z>> : <{ key <K>; value <V> }>
apply<:F:core.Call<(int32)->int32>&core.Pure><int32>:(f<&F>,x<int32>){->f(x)}
use<:F:core.CallOnce<(Pair<int8>,uint16)->int8>>:(f<F>){->f}
"#;
    let tree = parse_documented_at(source, 42).unwrap().block;
    let text = |span: Span| &source[span.start - 42..span.end - 42];
    let StmtKind::TypeAlias { params, .. } = &tree.stmts[0].kind else {
        panic!()
    };
    assert_eq!(params.len(), 3);
    assert_eq!(text(params[0].span), "K");
    assert_eq!(params[0].constraints.len(), 2);
    assert_eq!(text(params[0].constraints[0].span), "memory.Copy");
    assert_eq!(text(params[0].constraints[1].span), "tasks.Send");
    assert_eq!(params[1].constraints.len(), 1);
    assert_eq!(text(params[1].constraints[0].span), "tasks.Sync");
    assert!(params[2].constraints.is_empty());
    let StmtKind::GenericFunction {
        binders,
        ty: Some(result),
        ..
    } = &tree.stmts[1].kind
    else {
        panic!()
    };
    assert_eq!(text(result.span), "<int32>");
    let bounds = &binders[0].constraints;
    assert_eq!(bounds.len(), 2);
    assert_eq!(text(bounds[0].span), "core.Call<(int32)->int32>");
    assert_eq!(text(bounds[1].span), "core.Pure");
    let TypeKind::Apply { args, .. } = &bounds[0].kind else {
        panic!()
    };
    assert!(matches!(args[0].kind, TypeKind::Function { .. }));
    let StmtKind::GenericFunction { binders, .. } = &tree.stmts[2].kind else {
        panic!()
    };
    assert_eq!(
        text(binders[0].constraints[0].span),
        "core.CallOnce<(Pair<int8>,uint16)->int8>"
    );
}

#[test]
pub(crate) fn constrained_declarations_still_require_lexical_imports() {
    for (source, code) in [
        ("<A<:T:memory.Copy>>:<int8>", "E201"),
        ("f<:T:memory.Copy>:(x<T>){->x}", "B001"),
    ] {
        parse(source).unwrap();
        assert_eq!(crate::compile(source).unwrap_err()[0].code, code);
    }
}
