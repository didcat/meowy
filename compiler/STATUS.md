# meowy compiler handoff

## Stable non-null integer guards

A direct comparison against a compatible constant narrows a stable non-null
integer local on both branches. All six operators work in either operand
order. Finite sets stay exact. An interior exclusion preserves a larger
interval. The constant is traced to a checked literal through transparent
wrappers, immutable initializers or a single block emission.

The saved read must still identify the local after the other operand
finishes. A known version survives unrelated writes. A merged version
requires the same snapshot. Stored booleans and proof-dependent guards
supply no integer constraint. Nested matchers and short-circuit right
operands receive the selected domain.

## Next steps

1. Qualify the selected operand histories of a compound condition in
   [logical snapshots](src/check/dependencies/edges/forward/facts/state/snapshots/expressions/logical.rs).
   Verify the true edge of `&&` and the false edge of `||` against both
   operands, including a right-hand write and dependent control.
2. Use those histories in [branch transfer](src/check/dependencies/edges/forward/facts/state/snapshots/branches.rs).
   Check that the enclosing matcher in the [range fixture](../docs/conformance/sources/proof_integer_guard_range.mwy)
   admits exactly 0 through 9. Verify joins and the exact work and storage limits.

## Validation

All 524 scalar fact tests passed, including both operand orders across the
full `int8` range, extreme bounds, copy and write histories, and exact
publication limits. The native guard fixture matched stdout in debug and
release. The range and interior-exclusion proof fixtures each produced the
pinned B001 in both profiles. The catalog validates 542 fixtures and 37
reference records.

All 14 repository checks passed on LLVM/Clang/LLD/ar 23.1.5 and Rust 1.100.1,
including 3,917 library tests and 925 native tests. In debug and release,
521 required conformance cases passed, 21 pinned gaps remained and zero cases
failed. Non-null integer equality received human review. Nullable integer
equality, non-null integer ordering and stable integer guard refinement await
human review.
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
