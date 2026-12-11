# meowy compiler handoff

## Integer guard refinement

A direct comparison against a compatible constant narrows a stable non-null
integer local on both branches. All six operators work in either operand
order. Finite sets stay exact. An interior exclusion preserves a larger
interval. The constant is traced to a checked literal through transparent
wrappers, immutable initializers or a single block emission.

The saved read must still identify the local after the other operand
finishes. A known version survives unrelated writes. A merged version
requires the same snapshot. Stored booleans and proof-dependent guards
supply no integer constraint.

Enclosing matchers join the qualified states for each compound outcome. On
`&&` false and `||` true, the skipped and evaluated paths can both contribute.
The evaluated path retains right-hand writes and applies a terminal comparison
to a stable current version. Transparent wrappers preserve nested histories.
Missing or dependent evidence remains conservative. Guard metadata and the
complete branch join share the existing work and storage limits.

## Stable right operand boolean reads

The active slice applies the selected outcome to a stable boolean read on the
evaluated path. Preserve the read's local, version, origin and exact snapshot.
Verify both outcomes, joined versions, copies and ordinary joins. Reading a
stored flag can refine its boolean cell while the source integer keeps its
current domain. Missing and dependent evidence must remain conservative.
Direct branch refinement now constructs a state before the caller publishes it.
All 30 branch regressions passed, including stale reads, merged versions and
the existing work and storage limits.
The selected guard now carries the boolean read's point and applies the shared
check before the join. All 539 scalar fact tests passed, including nested and
merged reads, copies, stored flags and the join with a skipped path.
All 543 scalar fact tests passed. A stale read cannot narrow an equal cell from
a later snapshot. Missing and dependent reads grant no right-hand refinement.
Exact budgets publish the refinement and join together. Clippy passed.
The native short-circuit fixture matched stdout in debug and release for the
skipped and evaluated paths, the saved flag and the integer write. The three
integer guard fixtures passed too. Both proof fixtures returned their pinned
B001 in both profiles.
The catalog validates 545 fixtures and 37 reference records.

## Next steps

1. Update compiler documentation and run the full repository gate.

## Validation

All 536 scalar fact tests passed, including exact sparse sets, writes,
unavailable histories and atomic publication at exact limits. All three native
integer guard fixtures matched stdout in debug and release. The range and
interior-exclusion proof fixtures returned the pinned B001 in both profiles.
The catalog validates 544 fixtures and 37 reference records.

The full gate passed all 14 groups on LLVM/Clang/LLD/ar 23.1.5 and Rust 1.100.1.
It passed 3,929 library tests and 925 native tests. In debug and release,
523 required conformance cases passed, 21 pinned gaps remained and zero failed.

Nullable integer equality, non-null integer ordering and integer guard
refinement await human review.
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
