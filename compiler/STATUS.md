# meowy compiler handoff

## Record dispatch primaries

An eligible record-valued dispatch now retains its body's emitted primary when
the primitive receiver initializes and the body completes. The compiler checks
the dispatch and block edges independently. Scalar `$` reads recover the
receiver's original domain and origin even after the source changes. Nested
dispatches retain distinct receivers. Direct projections, immutable record
copies and nullable conversions now consume the dispatch body's saved primary.
Ordinary projected nullable conversions are described in the
[foundation guide](docs/FOUNDATION.md).

## Next steps

1. Update the foundation guide and structural evidence for dispatch primaries.
2. Run the full repository gate and record the outstanding limits.

## Validation

The regression reproduced the missing dispatch record before the change.
All 3,819 library tests pass. They cover stale edges and histories, exact budgets,
stopped receivers and bodies, opaque layouts, scalar and nullable conversions,
copied records, call arguments and nested dispatches. The required
`dispatch_saved_primary` case printed `receiver`, `body`, `7`, `7`, `11`, `true`
in both profiles. The stopped-dispatch and wrong-type source cases also passed.
All 521 catalog records validate. The full gate is pending.

The previous full gate passed on LLVM/Clang/LLD/ar 23.1.5 and Rust 1.100.0.
The 19 pinned conformance gaps and human review of the scalar analysis remain open.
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
