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
pub(crate) fn known_callbacks_preserve_runtime_argument_order_and_effects() {
    Case::new(
        r#"
debug : @"debug"
core : @"core"
<Unary> : <(int32) -> int32>
call <:F : core.Call<Unary>, :T><T> : (n <int32>, f <&F>, v <T>) { f(n); -> v }
apply <:F : core.CallOnce<Unary>><int32> : (f <F>, v <int32>) { -> f(v) }
log <int32> : (x <int32>) { debug.print(x); -> x }
inc <int32> : (x <int32>) { -> x + 1 }
ptr <Unary> : inc
debug.print(call({ debug.print("first"); -> 7 }, &log, { debug.print("last"); -> "done" }))
debug.print(apply(inc, 2))
debug.print(apply(ptr, 3))
"#,
    )
    .runs(b"first\nlast\n7\ndone\n3\n4\n");
}

#[test]
pub(crate) fn callback_environments_preserve_distinct_creation_times_and_shared_targets() {
    Case::new(
        r#"
debug : @"debug"
c : @"core"
<Read> : <c.Call<() -> boolean>>
both <:A : Read & c.Pure, :B : Read & c.Pure><{ a <boolean>; b <boolean> }> : (f <&A>, g <&B>) {
    -> a : f()
    -> b : g()
}
flag := true
first : () { -> flag }
alias : first
flag = false
second : () { -> flag }
flag = true
pair : both(&alias, &second)
debug.print(pair.a)
debug.print(pair.b)
reverse : both(&second, &first)
debug.print(reverse.a)
debug.print(reverse.b)
same : both(&alias, &first)
debug.print(same.a)
debug.print(same.b)
"#,
    )
    .runs(b"true\nfalse\nfalse\ntrue\ntrue\ntrue\n");
}

#[test]
pub(crate) fn nested_closures_use_the_saved_records_through_ordinary_and_generic_calls() {
    Case::new(
        r#"
debug : @"debug"
c : @"core"
apply <:F : c.Call<(int32) -> int32> & c.Pure><int32> : (f <&F>, x <int32>) { -> f(x) }
offset := 3
add : (x <int32>) { -> x + offset }
alias : add
offset = 10
another : (x <int32>) { -> x + offset }
offset = 20
wrap : (x <int32>) { -> alias(x) + another(x) + offset }
offset = 30
relay : (x <int32>) { -> apply(&wrap, x) }
debug.print(wrap(4))
debug.print(apply(&wrap, 4))
debug.print(relay(4))
debug.print(apply(&relay, 4))
debug.print(offset)
"#,
    )
    .runs(b"41\n41\n41\n41\n30\n");
}

#[test]
pub(crate) fn distinct_known_pointers_share_a_type_and_keep_their_call_order() {
    Case::new(
        r#"
c : @"core"
<Unary> : <(int32) -> int32>
compose <:F : c.Call<Unary>><int32> : (outer <&F>, inner <&F>, n <int32>) {
    -> outer(inner(n))
}
increment <int32> : (x <int32>) { -> x + 1 }
double <int32> : (x <int32>) { -> x * 2 }
a <Unary> : increment
b <Unary> : double
debug : @"debug"
debug.print(compose(&a, &b, 3))
debug.print(compose(&b, &a, 3))
debug.print(compose(&a, &b, 7))
debug.print(compose<Unary>(&b, &a, 4))
run <:F : c.CallOnce<Unary>><int32> : (f <F>) { -> f(7) }
debug.print(run<Unary>(increment))
debug.print(run<(int32) -> int32>(double))
"#,
    )
    .runs(b"7\n8\n15\n10\n8\n14\n");
}

#[test]
pub(crate) fn pure_callbacks_accept_completed_recursive_groups() {
    Case::new(
        r#"
c : @"core"
apply <:F : c.Call<(int32) -> int32> & c.Pure><int32> : (f <&F>, x <int32>) {
    -> f(x)
}
first <(int32) -> int32>
second <(int32) -> int32>
first <int32> : (n <int32>) 'result {
    | n == 0 | { 'result -> 1; 'result.leave() }
    -> second(n - 1)
}
second <int32> : (n <int32>) { -> first(n - 1) }
@"debug".print(apply(&first, 4))
"#,
    )
    .runs(b"1\n");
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
