use super::required::expression;
use crate::check::{
    Checker, Constant, Value,
    required::MAX_STEPS,
    tests::{accepts, rejects},
};
use crate::hir::Type;

#[test]
pub(crate) fn shift_calls_infer_only_the_value_width_from_context() {
    for body in [
        "x<uint8>:b.shl(128,1);y<uint8>:b.shr(x,1)",
        "k<usize>:1;x:b.shl(1,k);y<int32>:x",
        "k<usize>:1;x<int8>:b.shr(-128,k)+1",
        "r:{->v<uint16>:128;->v};k:{->n<usize>:2;->n};x:b.shl(r,k);y<uint16>:x",
        "x<uint8>:b.shl({->1;->tag:true},{->2;->tag:true})",
        "left:b.shl;right:b.shr;x<int16>:(1.(left,8)).(right,1)",
        "f<uint64>:(x<uint64>,k<usize>){->b.shl(x,k)};f(1,63)",
        "v<int32[b.shl(1,2)]>:[1,2,3,4]",
        "v<int8[1]><uint8[1]>:[b.shr(255,1)]",
        "1<usize>:2;x<int8>:b.shl(3,1)",
        "d:@\"debug\";x:b.shl(d.panic(\"stop\"),1)",
        "d:@\"debug\";x:b.shr(2,d.panic(\"stop\"))",
        "x:false&&(b.shl(1,32)==0)",
    ] {
        accepts(&format!(r#"b:@"bits";{body}"#));
    }
}

#[test]
pub(crate) fn shift_calls_check_arity_types_and_constant_counts_at_the_call() {
    for (body, code) in [
        ("b.shl(1)", "E212"),
        ("b.shr(1,2,3)", "E212"),
        ("k<int32>:1;b.shl(1,k)", "E212"),
        ("b.shl(1,true)", "E212"),
        ("b.shr(false,0)", "E222"),
        ("b.shl(2.5,0)", "E222"),
        ("x<uint8>:b.shl(256,0)", "E216"),
        ("x<int8>:1;y<int16>:b.shr(x,1)", "E207"),
        ("n<int8>:127;x:b.shl(n,0)+1", "E107"),
        ("{b:{->shl:1};b.shl(1,2)}", "B001"),
    ] {
        rejects(&format!(r#"b:@"bits";{body}"#), code);
    }

    for call in [
        "b.shl(n,8)",
        "n.(b.shr,4+4)",
        "b.shr(n,18446744073709551615)",
    ] {
        let source = format!(r#"b:@"bits";f:(n<uint8>){{{call}}}"#);
        let error = crate::compile(&source).unwrap_err().remove(0);
        assert_eq!(error.code, "E108", "{source}: {error:?}");
        assert_eq!(&source[error.span.start..error.span.end], call);
    }
}

#[test]
pub(crate) fn required_shifts_keep_checked_inputs_and_original_failures() {
    for body in [
        "<T>:{n<uint8>:b.shl(129,1);-><int32[n]>};v<T>:[7,9]",
        "n<int8>:-5;m:b.shr(n,1);<T>:{size:-m;-><int32[size]>};v<T>:[7,8,9]",
        "f:b.shl;c<usize>:1;x:1.(f,c);<T>:{-><uint8[x]>};v<T>:[7,9]",
    ] {
        accepts(&format!(r#"b:@"bits";{body}"#));
    }
    for (input, code, site) in [
        ("b.shl(v,8)", "E108", "b.shl(v,8)"),
        ("b.shr(v,1/0)", "E107", "1/0"),
        ("b.shl(v,9)+1", "E108", "b.shl(v,9)"),
    ] {
        let source =
            format!(r#"b:@"bits";|false|{{v<uint8>:1;bad:{input};<T>:{{n:bad;-><int32[n]>}}}}"#);
        let error = crate::compile(&source).unwrap_err().remove(0);
        assert_eq!(error.code, code, "{source}: {error:?}");
        assert_eq!(&source[error.span.start..error.span.end], site);
    }
    rejects(r#"b:@"bits";x:=1;n:b.shr(x,1);<T>:{-><int32[n]>}"#, "E211");
    rejects(
        r#"b:@"bits";k<usize>:=1;n:b.shl(1,k);<T>:{-><int32[n]>}"#,
        "E211",
    );
}

#[test]
pub(crate) fn required_shift_operands_keep_counts_independent_in_blocks_and_guards() {
    for body in [
        "n<uint8>:b.shl({->129},{->1});ok:n==2",
        "k<usize>:1;n<int8>:b.shr({->-3},k);ok:n == -2",
        "k<usize>:1;ok:b.shl(1,k)==2",
        "v<uint8>:1;ok:b.shl(v,{->1})>v",
        "v<int8>:-3;ok:b.shr({->v},1) == -2",
        "v<uint8>:1;ok:true||(b.shr(v,8)==0)",
        "v<uint8>:1;ok:true||(b.shl(v,{->1/0})==0)",
    ] {
        accepts(&format!(r#"b:@"bits";<T>:{{{body};|ok|-><int32>}};v<T>:7"#));
    }
    for (body, code) in [
        ("v<uint8>:1;ok:b.shr(v,{->8})==0", "E108"),
        ("v<uint8>:1;ok:b.shl(v,8)>0", "E108"),
        ("v<uint8>:1;k<int32>:1;ok:false&&(b.shr(v,k)==0)", "E212"),
        ("v<uint8>:1;k<int32>:1;ok:false&&(b.shl({->v},k)>0)", "E212"),
        ("v<uint8>:1;ok:b.shl(v,{->1/0})>0", "E107"),
    ] {
        rejects(&format!(r#"b:@"bits";<T>:{{{body};-><int32>}}"#), code);
    }
}

#[test]
pub(crate) fn skipped_shift_guards_charge_only_the_evaluated_prefix() {
    let mut checker = Checker::new();
    for source in [
        r#"true||(@"bits".shl(1,32)==0)"#,
        r#"false&&(@"bits".shr({->1},{->1/0})>0)"#,
    ] {
        let expr = expression(source);
        checker
            .required_root(expr.span, |checker| {
                checker.type_boolean(&expr, None)?;
                assert_eq!(checker.type_work.as_ref().unwrap().logical.steps, 2);
                Ok(())
            })
            .unwrap();
    }
}

#[test]
pub(crate) fn required_shift_calls_charge_once_and_reject_proof_inputs() {
    let mut checker = Checker::new();
    for stmt in crate::parser::parse(r#"b:@"bits";seed<uint8>:129"#)
        .unwrap()
        .stmts
    {
        checker.stmt(&stmt).unwrap();
    }
    let expr = expression("b.shl(seed,1)");
    for remaining in [2, 3] {
        let result = checker.required_root(expr.span, |checker| {
            checker.type_work.as_mut().unwrap().logical.steps = MAX_STEPS - remaining;
            checker.type_scalar(&expr, None)
        });
        if remaining == 2 {
            assert_eq!(result.err().unwrap().code, "E220");
        } else {
            assert!(matches!(
                result.unwrap(),
                Value::Static {
                    value: Constant::Int(2),
                    ty: Type::Int {
                        bits: 8,
                        signed: false
                    },
                }
            ));
        }
        assert!(!checker.required && checker.type_work.is_none());
    }

    checker.inputs.get_mut(&0).unwrap().derived = true;
    let result = checker.required_root(expr.span, |checker| checker.type_scalar(&expr, None));
    assert_eq!(result.err().unwrap().code, "E225");
}
