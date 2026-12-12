use crate::check::tests::{accepts, rejects};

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
