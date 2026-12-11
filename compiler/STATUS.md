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

## Signed integer negation

The checked result maps the saved non-null signed operand and omits its
minimum. Successful results retain the canonical set or interval with a fresh
origin. A known independent all-overflow input makes the normal successor
bottom. The operation retains its incoming state. Dependent overflow keeps
its control mark and an unavailable result. Result and successor publication
share the existing budgets.

Projected `-` uses the signed primary saved at step zero, including from an
inline emission or an eligible stored record. Later writes can change the
source while the saved domain determines checked completion. Projection,
operation and result are independently observed and share the work and
storage limits.

## Direct integer bitwise complement

The active slice maps the saved operand of resolved `bits.not` within its
declared signed or unsigned width. Finite sets stay exact and interval
endpoints reverse. The normal result has a fresh origin and follows the
ordinary completion edge. Missing histories and proof control retain their
existing boundaries.
The shared integer transfer validates the operand against its declared range
and maps a set or interval in reverse order. All 584 scalar fact tests passed
after this refactor, including signed negation and exact budgets.

## Next steps

1. Qualify direct `bits.not` in [unary effects](src/check/dependencies/edges/forward/effects/unary.rs)
   and [publish its result](src/check/dependencies/edges/forward/facts/state/snapshots/expressions/negation.rs).
   Verify signed and unsigned extrema, normalized sets and intervals, and
   fresh origins through resolved aliases and receiver calls.
2. Verify independent stages, missing and dependent evidence, and exact
   observation and publication budgets.
3. Verify native conformance in both profiles, refresh coverage and run the
   full repository gate.

## Validation

All 584 scalar fact tests passed, including projected operands across writes,
exact signed widths, dependent overflow, unavailable histories and atomic
budget failures. The projected native fixture and adjacent unary cases passed
in debug and release. Both integer guard proof fixtures returned their pinned
B001. The catalog validates 550 fixtures and 37 reference records.

The full gate passed all 14 groups on LLVM/Clang/LLD/ar 23.1.5 and Rust 1.100.1.
It passed 3,977 library tests and 925 native tests. In debug and release,
529 required conformance cases passed, 21 pinned gaps remained and zero failed.

Nullable integer equality, non-null integer ordering, scalar guard refinement
and unary negation await human review.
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
