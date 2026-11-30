# meowy compiler handoff

## Primitive receiver dispatch results

A completed dispatch with a null, boolean or supported integer receiver now
publishes the scalar or nullable value emitted by its body. A write before reading
`$` preserves the saved receiver. A later write preserves the emitted value.
Receiver initialization now carries its own type, owner and entry control. Reads
before a stopped body keep their saved value. A stopped receiver never initializes.
An empty body yields null at its own dispatch point. A conditional emission can
join its saved domain with null when both paths complete.

## Next steps

1. Update the foundation guide and structural evidence for primitive receivers.
2. Run the full repository gate.

## Validation

All 3,849 library tests pass. Inconsistent receiver types, source identities and
impossible completion reports reject before publication. Empty and conditional
dispatches retain the correct origin or null alternatives. The required
`dispatch_scalar_result` case printed the nested receiver `13`, saved value `7`
and updated local `11` in debug and release. The two stopped dispatch fixtures
and the saved record receiver fixture also passed. The full gate is pending.

The previous full gate passed on LLVM/Clang/LLD/ar 23.1.5 and Rust 1.100.0.
Conformance passed 503 required cases in both profiles, with 19 pinned gaps and
zero failures. Human review of the scalar analysis remains open.
[Full gate results](../STATUS.md#verification)

## Numeric shadowing implementation

A bound numeric root selects a member. An unbound root permits decimal fallback.
The [numeric guide](docs/NUMBERS.md) covers digit-leading names and the literal
escape. Both compiler profiles and editor suites cover this behavior.

## Still outside this compiler

- Transitive proof dependencies, per-query E225 checks, restart backedges,
  termination dependence, alias and composition histories, arithmetic and callee
  summaries remain open. Descriptor construction and type inspection must charge
  retained logical budgets before proof outcomes and flags can be enabled.
- General required evaluation, generic specialization, mixed union subtraction,
  first-class metatypes, package/manifest resolution, public FFI and broader
  ownership and deferred cleanup remain open.
- Full library, public artifact/replay and LSP support, minimum-platform and
  distribution qualification, and human release acceptance remain open.

[Project handoff](../STATUS.md) · [Compiler plan](../COMPILER.md) ·
[Proof contract](../docs/reference/stdlib/proof.md)
