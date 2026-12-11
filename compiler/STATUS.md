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

## Compound integer guards

The active slice must carry selected comparison histories into an enclosing
matcher. The range fixture must admit exactly 0 through 9. A later write to a
tested local invalidates its saved comparison, and dependent control blocks
narrowing. Ambiguous paths must retain their join and budget behavior.

The graph already qualifies both operand regions. The selected branch can reuse
the right operand's completed state, which includes the left branch's refinement
and any intervening writes. The opposite edge keeps the logical result join.
LLVM, Clang, LLD and ar match the 23.1.5 pin. Host Rust is 1.100.1.
Branch transfer now reuses the qualified right-hand state and applies the final
comparison against its current version. Qualification follows direct logical
results through transparent wrappers and compatible nested selections.
All 528 scalar fact tests passed. They cover the exact range, joined continuation,
replacement value, stored flag and dependent or missing right-hand controls.
All five compound tests passed. One-short budgets leave guard and branch
snapshots intact, and exact budgets admit both bounds after an unrelated write.
Rust formatting and Clippy with warnings denied passed.
Both native integer guard fixtures matched stdout in debug and release. The
range and interior-exclusion proof fixtures returned their pinned B001 in both
profiles. The compound range has structural evidence and awaits proof evaluation.
The conformance catalog validates 543 fixtures and 37 reference records.

## Next steps

1. Update the compiler documentation and handoffs and run the full repository
   gate across the compound guard slices.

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
