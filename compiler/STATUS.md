# meowy compiler handoff

## Immutable record receivers

The compiler checks an immutable record receiver against its producer's full
layout, including unread fields. Each reached `$` read keeps the saved primary
and its origin across writes to the original local. Nested dispatches use their
own receiver. Scalar and nullable projections from immutable copies preserve
the same value. A dispatch returns its body's emitted value on completion.
Reads before a stopped tail retain their own histories.

## Next steps

1. Pin the missing direct scalar result of a dispatch with a primitive receiver.
   Extend `scalar_dispatch_slots` to qualify the receiver entry when the body
   returns a scalar. Reuse the completed block slot for the emitted value.
   [Dispatch slot qualification](src/check/dependencies/edges/forward/facts/observations/slots/dispatch.rs)
2. Check scalar and nullable results, a source write before reading `$`, and
   stopped receivers and bodies. Run the library and full repository gates.

## Validation

All 3,836 library tests pass. Exact work and payload limits cover the receiver
index, graph observations and record publication. A stale owner or source block
fails before publication, and missing or incompatible values stay unavailable.
The required `dispatch_saved_record_receiver` case produced the expected inner
`13`, saved outer `7` and updated local `11` in debug and release. Both stopped
dispatch cases and the wrong-type case passed their original expectations.

All 14 repository checks passed on LLVM/Clang/LLD/ar 23.1.5 and Rust 1.100.0.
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
