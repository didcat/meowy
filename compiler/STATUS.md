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

Direct `!` preserves state through its observed operation. A qualified normal
result complements the saved operand's boolean domain and gives a live value
a fresh origin. Missing histories remain unavailable, bottom stays empty and
known proof dependencies propagate. Stage qualification and fact publication
share the scalar work and storage limits.

## Projected boolean negation

The active slice complements a qualified step-zero boolean primary. The result
uses the saved projected value even when a later write changes its original
source. Keep projection, operation and result observations independent and
preserve unavailable values, bottom, control and exact publication limits.
The saved operand check now accepts normal and projection ports. Its focused
regression verifies exact projection ownership and the missing fact and row
cases. All 555 scalar fact tests passed.
Projected boolean negation now qualifies its checked edges and preserves state
through an observed operation with matching primary evidence. All 557 scalar
fact tests passed, including independent stages and stale primary evidence.
Clippy passed.
Result publication now reads the exact saved projected operand and rechecks
the primary and scope before complementing it. All 560 scalar fact tests
passed, including inline and ascribed stored primaries, later writes, bottom,
bypasses and unsupported layouts. Clippy passed.
All 564 scalar fact tests passed. Missing evidence stays unavailable, known
dependencies propagate and stale evidence fails atomically. The projected
observation and result each pass at exact work and storage limits.
The native case compares inline and stored primary negation with the later
source values. It passed in debug and release alongside existing unary cases.
The two integer guard proof fixtures returned their pinned B001 in both profiles.
The conformance catalog validates 547 fixtures and 37 reference records.

## Next steps

1. Update the compiler documentation and run the full repository gate.

## Validation

All 554 scalar fact tests passed, including boolean negation domains, origins,
copies, bypasses, missing histories and exact budgets. The new native case and
the targeted unary and short-circuit cases passed in debug and release. The
range and interior exclusion proof fixtures returned the pinned B001 in both
profiles. The catalog validates 546 fixtures and 37 reference records.

The full gate passed all 14 groups on LLVM/Clang/LLD/ar 23.1.5 and Rust 1.100.1.
It passed 3,947 library tests and 925 native tests. In debug and release,
525 required conformance cases passed, 21 pinned gaps remained and zero failed.

Nullable integer equality, non-null integer ordering, scalar guard refinement
and direct boolean negation await human review.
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
