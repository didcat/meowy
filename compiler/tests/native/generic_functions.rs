use super::{Case, file_modules::case};

#[test]
pub(crate) fn imported_templates_preserve_definition_scope_and_module_identity() {
    let types = r#"
d : @"debug"
d.print("types")
<Key> : <uint16>
-> <Pair<:T>> : <{key <Key>; value <T>}>
-> pair<:T><Pair<T>> : (key <Key>, value <T>) { -> key : key; -> value : value }
"#;
    let entry = r#"
p : @"./types.mwy"
t : @"./types.mwy"
d : @"debug"
<Key> : <boolean>
alias : p.pair
a : alias<string>(65535, "ok")
b <p.Pair<Key>> : t.pair(1, true)
d.print(a.key)
d.print(a.value)
d.print(b.value)
"#;
    case(entry, &[("types.mwy", types)]).runs(b"types\n65535\nok\ntrue\n");

    for (source, code) in [
        ("-> forwarded : t.pair", "E214"),
        (
            "-> forwarded <(uint16, boolean) -> t.Pair<boolean>> : t.pair",
            "E207",
        ),
        (
            "forwarded <(uint16, boolean) -> t.Pair<boolean>> : t.pair",
            "E207",
        ),
        ("v : t.pair<int8>(1, 128)", "E216"),
        ("v : t.pair<int8, int32>(1, 2)", "E212"),
    ] {
        let entry = format!(r#"t : @"./types.mwy"; {source}"#);
        let module = case(&entry, &[("types.mwy", types)]);
        for profile in ["debug", "release"] {
            let result = module.command("check", &["--json", "--profile", profile]);
            let error = String::from_utf8_lossy(&result.stderr);
            assert_eq!(result.status.code(), Some(1), "{error}");
            assert!(result.stdout.is_empty());
            assert!(error.contains(&format!("\"code\":\"{code}\"")), "{error}");
            assert!(error.contains("main.mwy"), "{error}");
        }
    }
}

#[test]
pub(crate) fn constrained_field_reads_and_dereferences_keep_caller_storage() {
    Case::new(
        r#"
memory : @"memory"
debug : @"debug"
<D<:K, :V, :Y, :Z>> : <{ key <K>; value <V>; context <Y>; status <Z> }>
-> copy_key<:K : memory.Copy, :V, :Y, :Z><K> : (source <&D<K, V, Y, Z>>) {
    -> source.key
}
copy <:T : memory.Copy> : (value <&T>) { -> *value }
read <:T : memory.Copy> : (value <&!T>) { first : *value; -> *value }

n := 7
item : { -> key : &n; -> value : 3; -> context : true; -> status : "ok" }
saved : copy_key(&item)
debug.print(*saved)
debug.print(copy(&saved) == &n)
n = 9
debug.print(read(&!n))
n = 11
debug.print(n)
"#,
    )
    .runs(b"7\ntrue\n9\n11\n");
}

#[test]
pub(crate) fn explicit_wrapper_exposes_a_concrete_function() {
    Case::new(
        r#"
identity <:T> : (x <T>) { -> x }
-> echo <int32> : (value <int32>) { -> identity<int32>(value) }
@"debug".print(echo(42))
"#,
    )
    .runs(b"42\n");
}
