# meowy compiler handoff

## Immutable record receivers

An initialized immutable record receiver now retains the identity and scalar
primary type of its original producer. Qualification checks the complete layout
against the checked receiver local, including unread field names, types and
mutability. A record-valued dispatch with this receiver can return an independent
primary. The graph now records the receiver's initialization and entry control
independently of the dispatch result, including a body that later stops.
Each reached record `$` read keeps the saved primary and its origin without
attaching a storage version. Nested dispatches use their own receiver.
Scalar and nullable projections from `$` and immutable copies of it now reuse
that saved primary. Completed record, scalar and nullable dispatch results carry
their body's emitted value. A later stop preserves earlier reads only.

## Next steps

1. Refresh the structural evidence for record receivers and the foundation guide.
2. Run the full repository gate and update the handoff.

## Validation

The baseline reproduced a missing dispatch result for an immutable record input.
All 3,836 library tests pass. Exact work and payload limits cover the receiver
index, graph observations and record publication. A stale owner or source block
fails before publication, and missing or incompatible values stay unavailable.
The required `dispatch_saved_record_receiver` case produced the expected inner
`13`, saved outer `7` and updated local `11` in debug and release. Both stopped
dispatch cases and the wrong-type case passed their original expectations.

The previous full gate passed on LLVM/Clang/LLD/ar 23.1.5 and Rust 1.100.0.
Conformance passed 502 required cases in both profiles, with 19 pinned gaps and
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
