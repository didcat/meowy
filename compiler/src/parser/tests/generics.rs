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
        ("<A<:T:memory.Copy>>:<int8>", "B001"),
        ("f<:T>:(x<T>){->x}", "B001"),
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
