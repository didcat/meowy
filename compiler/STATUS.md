# meowy compiler handoff

## Scalar guard refinement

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

A stable boolean read at the end of the evaluated path narrows its own cell
in the exact saved snapshot, including after versions merge. A stored flag
supplies its own boolean value. Earlier integer observations stay historical.
The refinement and subsequent join publish together within existing budgets.

## Direct boolean negation

The active slice complements a saved non-null boolean domain at the observed
normal result. The result gets a fresh origin. Skipped and bottom paths,
missing operands, enclosing control and proof-dependent values retain their
existing distinctions. Qualification and publication share the scalar work
and storage limits.
Wrapper qualification now validates direct unary edges and preserves the
observed operation state. All 547 scalar fact tests passed, including partial
stages, projected and nonboolean exclusions, stale edges and exact observation
limits. Clippy passed.
Comparisons and integer guards now use the shared scalar operand lookup. Its
history checks and publication behavior are unchanged. All 547 scalar fact
tests passed again.
Normal negation results now complement their saved boolean domains with fresh
origins and retain known control. All 550 scalar fact tests passed, including
copies, branches and bypass paths. Clippy passed.
All 554 scalar fact tests passed. Boundary tests cover missing and dependent
control, stale and nonboolean operands, stopped inputs and exact work and
storage limits. Clippy passed.
The native fixture covers a saved negation across a write and both evaluation
and skipping of a negated call. It passed in debug and release alongside the
existing unary and short-circuit cases. Both integer guard proof fixtures
returned their pinned B001 in both profiles.
The conformance catalog validates 546 fixtures and 37 reference records.

## Next steps

1. Update documentation and run the full repository gate.

## Validation

All 543 scalar fact tests passed, including nested and merged boolean reads,
copies, unavailable histories and exact guard and branch budgets. Four native
guard fixtures matched stdout in debug and release. The range and interior
exclusion proof fixtures returned the pinned B001 in both profiles.
The catalog validates 545 fixtures and 37 reference records.

The full gate passed all 14 groups on LLVM/Clang/LLD/ar 23.1.5 and Rust 1.100.1.
It passed 3,936 library tests and 925 native tests. In debug and release,
524 required conformance cases passed, 21 pinned gaps remained and zero failed.

Nullable integer equality, non-null integer ordering and scalar guard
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
