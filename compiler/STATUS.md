# meowy compiler handoff

## Stable non-null integer guards

Direct `<`, `<=`, `>` and `>=` classify the boolean outcomes of two saved
operands of the same non-null integer type. Independent operands admit all
pairs. A shared origin admits only equal pairs in the intersection. A write
during the right operand preserves the earlier left read. Missing inputs
stay unknown, and a stopped operand produces no comparison result.
The integer domain now intersects a set or inclusive interval with either
edge of a comparison against a constant. Removing an interior interval value
preserves its hull. A remaining interval of at most 16 values becomes a set.
Two-valued, independent guards now retain the operand read, constant and
comparison direction when the constant has a checked integer literal origin.
Named constants follow qualified immutable initializers. A block can supply
its single observed primary emission. A mutable read or a copy sourced from
it cannot qualify a bound.
Groups and unchanged ascriptions preserve a direct test. Reading a saved
boolean supplies its value without reapplying the original comparison.
Both guard edges intersect the current cell after checking the saved read.
A replacement version keeps its own facts. Reads with merged versions
qualify at the same snapshot, and interior interval exclusions reuse the
existing state.

## Next steps

1. Run the full repository gate and update both handoffs.
2. Carry the selected operand states of a compound logical condition into
   its enclosing matcher. Check the range in the
   [descriptor fixture](../docs/conformance/sources/proof_integer_guard_range.mwy)
   structurally while proof query evaluation remains open.

## Validation

All 19 scalar domain tests passed, including enumeration of both constraints,
extreme endpoints, input validation and exact work limits.
All eight guard snapshot tests passed, including qualification of reversed
operands, wrapped comparisons, copied booleans and dependent control.
All 19 branch tests passed, including both operand orders for every operator
across the full `int8` range, replacement writes and sparse merged locals.

All 524 scalar fact tests passed. Short-circuit operands receive their
edge's domain, nested matcher arms narrow to the exact set 0 through 9,
and separate joins with identical values keep their own histories. Both
new and reused branch states passed exact work and storage checks.
The required integer guard fixture matched stdout in debug and release for
both range endpoints, fallthrough and a write in the right operand. The
catalog validates 542 fixtures and 37 reference records. The range and
interior-exclusion descriptor fixtures each produced the pinned B001 in
both profiles. Both still require acceptance.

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
