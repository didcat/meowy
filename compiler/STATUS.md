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

1. Pin source execution and type rejection in the conformance catalog, verify
   both profiles and regenerate coverage. Document the analysis boundary and
   run the full repository gate.

## Validation

All 513 scalar fact tests passed, including guard use, exact publication limits
and rejection of stale width or signedness on either side. The preceding full
library run passed 3,903 tests. Ordering coverage includes all eight integer
types, independent calls, copies, right-hand writes, wide intervals, sparse
intersections, inclusive endpoints and exact domain work limits. The current
catalog validates 535 fixtures and 37 reference records.

The previous full gate passed on LLVM/Clang/LLD/ar 23.1.5 and Rust 1.100.1.
In debug and release, 516 required conformance cases passed, with 19 pinned
gaps and zero failures. The prior non-null integer slice received human
review. Nullable integer equality awaits human review.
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
