use super::super::tests::{accepts, rejects};

#[test]
pub(crate) fn inline_right_primaries_supply_left_literal_widths() {
    for source in [
        "f:(n<int8>){result:20+{->n;->tag:false};check<int8>:result}",
        "n<uint16>:7;result:20+(({->n;->tag:false}));check<uint16>:result",
        "n<float32>:1.5;result:2.0+{->n;->tag:false};check<float32>:result",
        "n<int8>:1;result:-128+{->n;->tag:false};check<int8>:result",
        "n<int8>:1;result:-(20)+{->n;->tag:false};check<int8>:result",
        "n<int8>:=4;result:20+{n=7;->n+1;->tag:false};check<int8>:result",
        "n<int32>:4;result:20+{n<int8>:7;copy:n;->copy;->tag:false};check<int8>:result",
        "<T>:<int32>;result:20+{<T>:<int8>;n<T>:7;->n;->tag:false};check<int8>:result",
        "result:20+{->field<int8>:7;->field};check<int8>:result",
        "n<int8>:7;result:20+{->n~<int8>;->tag:false};check<int8>:result",
        "row:{->field<int8>:7};result:20+{->row.field;->tag:false};check<int8>:result",
        "f<int8>:(){->7};result:20+{->f();->tag:false};check<int8>:result",
        "n<int8>:7;result:20+{20<int8>:n;->20;->tag:false};check<int8>:result",
        r#"n<int8>:7;20<int16>:1;result:@"core".literal(20)+{->n;->tag:false};check<int8>:result"#,
    ] {
        accepts(source);
    }
}

#[test]
pub(crate) fn inline_bit_calls_resolve_widths_without_using_shift_counts() {
    for body in [
        "r:1+{->b.shr(n,k)};check<uint8>:r",
        "r:1+'rhs{move:b.shl;'rhs->n.(move,k)};check<uint8>:r",
        "r:1+{m:@\"bits\";mask:m.and;->mask(3,n)};check<uint8>:r",
        "r:1+{->@\"bits\".not(n)};check<uint8>:r",
        "r:1+{->b.shl(1,k)};check<int32>:r",
        "r:1+{n<int16>:3;->b.shl(n,k)};check<int16>:r",
        "f<int16>:(a<uint8>,k<usize>){->2};g:b.shl;r:1+{g:f;->g(n,k)};check<int16>:r",
    ] {
        accepts(&format!(r#"b:@"bits";n<uint8>:3;k<usize>:1;{body}"#));
    }
    rejects(r#"b:@"bits";n<uint8>:3;r:256+{->b.shr(n,1)}"#, "E216");
    rejects(r#"b:@"bits";n<uint8>:3;r:256+{->b.shr(n)}"#, "E212");
    rejects(
        r#"b:@"bits";n<uint8>:3;r:256+{b:{->shr:1};->b.shr(n,1)}"#,
        "B001",
    );
}

#[test]
pub(crate) fn inline_generic_hints_follow_only_the_selected_primary_argument() {
    for source in [
        "<Id<:T>>:<T>;x:10+{n<Id<int8>>:7;->n};check<int8>:x",
        "x:10+{<Id<:T>>:<T>;n<Id<int8>>:7;->n};check<int8>:x",
        "<Pick<:X,:Y>>:<Y>;x:10+{n<Pick<int16,uint8>>:7;->n};check<uint8>:x",
        "<Pick<:X,:Y>>:<Y>;<Rev<:X,:Y>>:<Pick<Y,X>>;x:10+{n<Rev<int8,uint16>>:7;->n};check<int8>:x",
        "<Box<:T>>:<{-><T>;tag<boolean>}>;x:10+{b<Box<int8>>:{->7;->tag:true};->b};check<int8>:x",
        "<T>:<int8>;<Fix<:X>>:<T>;x:10+{<T>:<int32>;n<Fix<T>>:7;->n};check<int8>:x",
        "<Id<:T>>:<T>;x:1.0+{n<float32>:2.0;->n~<Id<float32>>};check<float32>:x",
        "<Id<:T>>:<T>;x:1+{<Id<:T>>:<uint16>;n<Id<int8>>:7;->n};check<uint16>:x",
    ] {
        accepts(source);
    }
    rejects("<Id<:T>>:<T>;x:128+{n<Id<int8>>:7;->n}", "E216");
    rejects("<Id<:T>>:<T>;x:128+{n<Id<int8,uint8>>:7;->n}", "E212");
    rejects(
        "<Id<:T>>:<T>;x:1+{n<Id<({bad:1/0;-><int8>})>>:7;->n}",
        "E107",
    );
}

#[test]
pub(crate) fn inline_generic_calls_follow_declaration_scope_and_the_result_binder() {
    for source in [
        "f<uint8>:(){->7};x:1+{f<:T>:(v<T>){->v};->f(2)};y<int32>:x",
        "f<uint8>:(){->7};x:1+{f<:T>:(v<T>){->v};n<uint16>:2;->f(n)};y<uint16>:x",
        "f<:T>:(v<T>){->v};x:1+{->f<uint8>(2)};y<uint8>:x",
        "f<:T>:(v<T>){->v};n<uint8>:7;x:1+{->f(n)};y<uint8>:x",
        "f<:T>:(v<T>){->v};n<uint8>:7;x:1+{g:f;->n.(g)};y<uint8>:x",
        "<N>:<uint16>;f<:T><N>:(x<T>,y<N>){->y};r:1+{<N>:<int8>;->f(false,2)};v<uint16>:r",
        "pick<:K,:V><V>:(x<K>,y<V>){->y};x:1+{<A<:T>>:<T>;->pick<boolean,A<uint8>>(true,4)};u<uint8>:x",
        "first<:T>:(a<T>,b<T>){->a};x:1+{n<uint8>:2;->first(3,n)};v<uint8>:x",
        "second<:A,:B><B>:(a<A>,b<B>){->b};p<int16>:1;q<float32>:1.0;x:2.0+{->p.(second,q)};v<float32>:x",
    ] {
        accepts(source);
    }
    for (body, code) in [
        ("x:256+{->id<uint8>(2)}", "E216"),
        ("x:256+{->id<uint8,int16>(2)}", "E212"),
        ("x:256+{->id<uint8>(2,3)}", "E212"),
        ("x:256+{->id<Missing>(2)}", "E202"),
        ("x:256+{->id<({bad:1/0;-><uint8>})>(2)}", "E107"),
    ] {
        rejects(&format!("id<:T>:(v<T>){{->v}};{body}"), code);
    }
}

#[test]
pub(crate) fn inline_right_primary_hints_preserve_default_and_explicit_types() {
    accepts("result:20+{->7;->tag:false};check<int32>:result");
    accepts("n<int8>:4;result:20+{n:7;->n;->tag:false};check<int32>:result");
    rejects(
        "n<int8>:7;offset<int16>:20;result:offset+{->n;->tag:false}",
        "E207",
    );
    rejects("n<int8>:7;20<int16>:1;result:20+{->n;->tag:false}", "E207");
    rejects("n<int8>:7;result:128+{->n;->tag:false}", "E216");
    rejects("n<int8>:1;result:-(128)+{->n;->tag:false}", "E216");
    rejects("flag:=false;result:20+{|flag|->1;->tag:false}", "E204");
    rejects("result:20+{->missing;->tag:false}", "E201");
}

#[test]
pub(crate) fn inline_right_conditional_primaries_hint_agreeing_widths() {
    for source in [
        "f:(n<int8>,flag<boolean>){r:20+{|flag|->n;|!flag|->n+1;->tag:false};check<int8>:r}",
        "f:(n<float32>,flag<boolean>){r:2.0+{copy<float32>:n;|flag| |true|->copy;|!flag|->n};check<float32>:r}",
    ] {
        accepts(source);
    }
}

#[test]
pub(crate) fn inline_right_conditional_hints_preserve_checker_constraints() {
    rejects(
        "f:(n<int8>,flag<boolean>){result:20+{|flag|->n;->tag:false}}",
        "E204",
    );
    for source in [
        "f:(n<int8>,wide<int16>,flag<boolean>){result:20+{|flag|->n;|!flag|->wide}}",
        "f:(n<int8>,flag<boolean>){result:20+{|flag|->n;|!flag|->1}}",
        "f:(n<int8>,off<int16>,flag<boolean>){result:off+{|flag|->n;|!flag|->n}}",
    ] {
        rejects(source, "E207");
    }
}

#[test]
pub(crate) fn inline_right_labeled_primaries_supply_left_literal_widths() {
    for source in [
        "n<int8>:5;r:20+'rhs{->n;->tag:false};check<int8>:r",
        "n<int8>:5;r:20+'rhs{'rhs->n;->tag:false};check<int8>:r",
        "r:2.0+(('rhs{'rhs->field<float32>:1.5;'rhs->field}));check<float32>:r",
        "f:(n<int8>,flag<boolean>){r:20+'rhs{|flag|'rhs->n;|!flag|->n+1};check<int8>:r}",
        "n<uint16>:5;r:20+'2{|true| |true|'2->n};check<uint16>:r",
    ] {
        accepts(source);
    }
}

#[test]
pub(crate) fn inline_right_labeled_hints_ignore_other_primary_targets() {
    for source in [
        "n<int8>:5;w<int16>:7;'out{r:20+'rhs{'out->w;'rhs->n};check<int8>:r}",
        "n<int8>:5;w<int16>:7;'out{r:20+'rhs{|true|'out->w;->n};check<int8>:r}",
        "n<int8>:5;w<int16>:7;r:20+'rhs{'rhs{'rhs->w};->n};check<int8>:r",
        "n<int8>:5;'out{r:128+'rhs{'out->n;->1};check<int32>:r}",
    ] {
        accepts(source);
    }
    rejects("n<int8>:5;r:20+'rhs{'missing->n;->n}", "E201");
    rejects("n<int8>:5;'out{r:128+'rhs{'out->n;->tag:true}}", "E204");
}

#[test]
pub(crate) fn inline_right_labeled_hints_preserve_completion_and_width_checks() {
    rejects(
        "f:(n<int8>,flag<boolean>){r:20+'rhs{|flag|'rhs.leave();'rhs->n}}",
        "E204",
    );
    rejects("n<int8>:5;r:20+'rhs{->n;'rhs->n}", "E205");
    rejects(
        "f:(n<int8>,w<int16>,flag<boolean>){r:20+'rhs{|flag|'rhs->n;|!flag|->w}}",
        "E207",
    );
    rejects("n<int8>:5;20<int16>:1;r:20+'rhs{'rhs->n}", "E207");
    rejects("n<int8>:5;r:128+'rhs{'rhs->n}", "E216");
}

#[test]
pub(crate) fn operand_record_contexts_keep_explicit_result_and_field_constraints() {
    for source in [
        "x<int32>:{->3;->tag:true}",
        "f<int32>:(){->3;->tag:true}",
        "x<int32>:3.{->$;->tag:true}",
        "x<{tag<boolean>}>:{->tag:true;->extra:1}",
        "x<{-><int32>;tag<boolean>}>:{->3;->tag:1}",
        "a:{->3;->tag:true};x:a=={->3;->tag:true;->extra:1}",
    ] {
        rejects(source, "E207");
    }
    rejects("f<int32>:(){flag:=false;|flag|->1}", "E204");
    accepts("a:{->3;->tag:true};x:a=={->3;->tag:false}");
    accepts("a:3.{->$;->tag:true};x:a+(4.{->$;->tag:false}~<{-><int32>;tag<boolean>}>)");
}

#[test]
pub(crate) fn operand_record_contexts_keep_scalar_widths_and_initialization_checks() {
    for source in [
        "n<uint8>:7;x:n+{->7};y:{->7}+n",
        "n<uint64>:7;x:n+(({->4294967296}))",
        "n<float32>:1.5;x:(({->2.0}))+n",
    ] {
        accepts(source);
    }
    for source in ["n<uint8>:7;x:n+{->256}", "n<uint8>:7;x:(({->256}))+n"] {
        rejects(source, "E216");
    }
    rejects("n<uint8>:7;wide<uint16>:1;x:n+{->wide}", "E207");
    rejects("n<uint8>:7;flag:=false;x:n+{|flag|->1}", "E204");
}

#[test]
pub(crate) fn operand_record_hints_allow_fields_in_blocks_groups_and_dispatches() {
    for op in ["+", "-", "*", "/", "%", "<", "<=", ">", ">="] {
        for body in [
            "{->4;->tag:false}",
            "((({->4;->tag:false})))",
            "4.{->$;->tag:false}",
            "((4.{->$;->tag:false}))",
        ] {
            accepts(&format!(
                "a:3.{{->$;->tag:true}};x:a{op}{body};y:{body}{op}a"
            ));
        }
    }
    accepts("x:3=={->3;->tag:true};y:false!={->true;->tag:true}");
    accepts("x:\"cat\"<{->\"dog\";->tag:true};y:null=={->tag:true}");
}

#[test]
pub(crate) fn operand_record_hints_keep_primary_widths_and_nested_composition() {
    for source in [
        "n<uint8>:7;x:n+{->255;->tag:300};y:(({->255;->tag:300}))+n",
        "n<uint8>:7;x:n+0.{->1;->tag:true}",
        "n<uint64>:7;x:n+{->{->4294967296;->a:true};->z:300}",
        "n<uint64>:7;x:n+{->(({->4294967296;->a:true}));->z:300}",
        "n<float32>:1.5;x:(({->2.0;->tag:true}))+n",
        "r:{->3;->a:true};x:1+{->r;->z:false}",
        "x:1+'outer{{'outer->2;'outer->tag:true}}",
        "flag:=true;x:1+'outer{|flag|{'outer->2;'outer->tag:true;'outer.leave()};->3;->tag:false}",
    ] {
        accepts(source);
    }
    for source in [
        "n<uint8>:7;x:n+{->256;->tag:true}",
        "n<uint8>:7;x:n+0.{->256;->tag:true}",
    ] {
        rejects(source, "E216");
    }
    rejects("n<uint8>:7;x:n+0.{->$;->tag:true}", "E207");
    rejects("flag:=false;x:1+{|flag|->3;->tag:true}", "E204");
    rejects("x:1+{->3;->tag:true;->tag:false}", "E205");
    rejects("x:1+{->(({->3;->tag:true}));->tag:false}", "E205");
    rejects("x:1+{->3;->tag<int32>:{->4;->extra:true}}", "E207");
}
