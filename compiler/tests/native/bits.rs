use super::Case;

#[test]
pub(crate) fn bit_functions_keep_exact_widths_and_source_order_in_both_profiles() {
    let case = Case::new(
        r#"
b:@"bits"
d:@"debug"
mark<int32>:(n<int32>){d.print(n);->n}
combine:b.and
flip:b.not
small<uint8>:flip(0)
signed<int8>:flip(-128)
wide<uint64>:b.xor(18446744073709551615,0)
d.print(small)
d.print(signed)
d.print(wide)
d.print(b.or(b.xor(combine(5,3),8),2))
d.print(mark(1).(b.or,mark(2)))
d.print(b.and(mark(0),mark(3)))
"#,
    );
    for profile in ["debug", "release"] {
        let output = case.command("run", &["--profile", profile]);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            output.stdout,
            b"255\n127\n18446744073709551615\n11\n1\n2\n3\n0\n3\n0\n"
        );
        assert!(output.stderr.is_empty());
    }
}

#[test]
pub(crate) fn shifts_keep_runtime_signs_and_evaluate_each_operand_once() {
    Case::new(
        r#"
b:@"bits"
d:@"debug"
shift:b.shr
signed<int16>:(v<int16>,k<usize>){->v.(shift,k)}
unsigned<uint16>:(v<uint16>,k<usize>){->shift(v,k)}
d.print(signed(-3,1))
d.print(unsigned(65533,1))
n<uint8>:=129
k<usize>:=1
result:b.shl({->n;->first:true;n=7;d.print(n)},{->k;->second:true;k=9;d.print(k)})
d.print(result)
|false|d.print(b.shr(n,k))
"#,
    )
    .runs(b"-2\n32766\n7\n9\n2\n");
}

#[test]
pub(crate) fn stopped_shift_values_skip_count_evaluation_and_later_effects() {
    let source = r#"b:@"bits";d:@"debug";k<usize>:(){d.print("count");->256};b.shl(d.panic("stop"),k());d.print("late")"#;
    let case = Case::new(source);
    let panic = r#"d.panic("stop")"#;
    let start = source.find(panic).unwrap();
    let end = start + panic.len();

    for profile in ["debug", "release"] {
        let output = case.command("run", &["--profile", profile]);
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        assert_eq!(
            output.stderr,
            format!("panic[P006]: stop at bytes {start}..{end}\n").as_bytes()
        );
    }
}

#[test]
pub(crate) fn bitwise_operator_spellings_are_rejected_but_other_punctuation_remains() {
    for source in ["x:1&2", "x:1|2", "x:1^2", "x:~1"] {
        let result = Case::new(source).command("check", &["--json"]);
        assert_eq!(result.status.code(), Some(1), "{source}");
        assert!(
            String::from_utf8_lossy(&result.stderr).contains("E004"),
            "{source}"
        );
    }
    Case::new(
        r#"
d:@"debug"
x:=7
r:&x
d.print(*r)
d.print(true&&(!false||false))
|x<int32>|d.print(x~<int32>)
d.print(x%3)
"#,
    )
    .runs(b"7\ntrue\n7\n1\n");
}
