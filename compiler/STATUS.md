# meowy compiler handoff

## Immutable record receivers

An initialized immutable record receiver now retains the identity and scalar
primary type of its original producer. Qualification checks the complete layout
against the checked receiver local, including unread field names, types and
mutability. A record-valued dispatch with this receiver can return an independent
primary. Recovering the saved primary through `$` is the active work.

## Next steps

1. Qualify the graph and control history up to receiver initialization, including
   a body that later stops. Publish a saved record fact at each scoped `$` read.
   Test nested scopes and writes to the original local.
2. Connect those reads and copies to the original receiver primary slot, scalar
   and nullable conversions, and completed dispatch results. Verify sparse stages
   and exact work limits. Add a required native source case, refresh the evidence
   and run the full repository gate.

## Validation

The baseline reproduced a missing dispatch result for an immutable record input.
All 3,823 library tests pass after input qualification, including copied inputs,
stopped bodies, opaque sources and drift in an unread suffix.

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
