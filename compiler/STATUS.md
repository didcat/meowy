# meowy compiler handoff

## Non-null integer ordering

Direct `<`, `<=`, `>` and `>=` classify the boolean outcomes of two saved
operands of the same non-null integer type. Independent operands admit all
pairs. A shared origin admits only equal pairs in the intersection. A write
during the right operand preserves the earlier left read. Missing inputs
stay unknown, and a stopped operand produces no comparison result.
Guard tests now check the writes reachable on true and false edges, dependent
control and missing histories. Exact work and storage tests cover both
singleton and two-valued ordered results.

## Next steps

1. Implement intersection with a compatible integer constant in the
   [integer domain](src/check/dependencies/edges/forward/facts/domain/integers.rs).
   Test both guard edges, canonical sets, interval endpoints, interior
   exclusions for `!=` and extreme bounds within the work budget.
2. Apply those constraints to a stable local in the
   [branch transfer](src/check/dependencies/edges/forward/facts/state/snapshots/branches.rs).
   Verify the saved read still identifies the current cell after evaluating
   the other operand. Cover reversed operands, intervening writes and dependent
   control against the [guard contract](../docs/reference/stdlib/proof.md#transfers-and-guards).

## Validation

All 513 scalar fact tests passed, including guard use, exact publication limits
and rejection of stale width or signedness on either side. Four source
fixtures passed in debug and release. They cover signed and unsigned extrema,
a right-hand write, P002 before a comparison returns, E213 for mixed
signedness and E222 for nullable ordering. The regenerated catalog validates
539 fixtures and 37 reference records.

All 14 repository checks passed on LLVM/Clang/LLD/ar 23.1.5 and Rust 1.100.1,
including 3,906 library tests and 925 native tests. In debug and release,
520 required conformance cases passed, with 19 pinned gaps and zero failures.
Non-null integer equality received human review. Nullable integer equality
and non-null integer ordering await human review.
[Project verification](../STATUS.md#verification)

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
