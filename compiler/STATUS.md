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

## Boolean negation

Direct `!` preserves state through its observed operation. A qualified normal
result complements the saved operand's boolean domain and gives a live value
a fresh origin. Missing histories remain unavailable, bottom stays empty and
known proof dependencies propagate. Stage qualification and fact publication
share the scalar work and storage limits.

Projected `!` reads the saved step-zero boolean primary from an inline block or
eligible immutable record. Later writes to the source local preserve that
saved operand. Projection, operation and result each require independent
observations, and unavailable stages supply no operand or result domain.

## Direct signed integer negation

The active slice maps saved non-null signed integer domains through `-` at the
checked result edge. The signed minimum contributes no result. A known,
independent all-overflow operand makes the normal successor bottom. Keep the
operand and operation histories, known proof control, and the existing work
and storage limits.
The signed domain transfer is available to unit tests before snapshot wiring.
It validates the width, omits its minimum and canonicalizes the remaining
values. Four domain tests passed, including all `int8` singletons, all signed
widths, malformed inputs and exact work limits.
Observation now qualifies direct signed operations and their checked result
edges. All 570 scalar fact tests passed, including independent stages and
atomic rejection of an unchecked edge. Clippy passed. Result publication is
pending.
Expression publication now reserves a bottom successor and its fact before
updating the normal row. All 571 scalar fact tests passed, including the
combined budget test and preservation of the incoming state.
Signed negation is wired to the observed result and publishes bottom only for
an independently known failed completion. All 574 scalar fact tests passed,
including exact full ranges, mixed sets, saved copies, all-overflow bottom and
the live bypass of an overflowing branch.
All 578 scalar fact tests passed. Missing and dependent inputs retain their
control boundaries. Out-of-width operands reject, and the checked result and
bottom state publish together at exact budgets. Clippy passed.
Native fixtures now cover a successful saved negation, a runtime overflow and
the constant overflow diagnostic. Both profiles matched the saved output and
P002 at runtime, and E107 for the constant overflow. Adjacent unary cases
passed and the two integer guard proof fixtures returned their pinned B001.
The conformance catalog validates 549 fixtures and 37 reference records.

## Next steps

1. Update the compiler documentation and run the full repository gate.

## Validation

All 564 scalar fact tests passed, including saved projections, independent
stages, unavailable histories, known control and exact budgets. The projected
negation native case and adjacent unary cases passed in debug and release.
Both integer guard proof fixtures returned their pinned B001 in both profiles.
The catalog validates 547 fixtures and 37 reference records.

The full gate passed all 14 groups on LLVM/Clang/LLD/ar 23.1.5 and Rust 1.100.1.
It passed 3,957 library tests and 925 native tests. In debug and release,
526 required conformance cases passed, 21 pinned gaps remained and zero failed.

Nullable integer equality, non-null integer ordering, scalar guard refinement
and boolean negation await human review.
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
