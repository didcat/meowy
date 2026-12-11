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

The checked result maps the saved non-null signed operand and omits its
minimum. Successful results retain the canonical set or interval with a fresh
origin. A known independent all-overflow input makes the normal successor
bottom. The operation retains its incoming state. Dependent overflow keeps
its control mark and an unavailable result. Result and successor publication
share the existing budgets.

## Projected signed integer negation

The active slice maps a saved signed primary on the checked result edge.
Later writes must leave the saved domain and its overflow outcome intact.
Projection, operation and result remain independently observed. Missing
histories and proof-dependent overflow keep their conservative boundaries.
The unary classifier now admits signed primary projections through the shared
checked transfer. All 580 scalar fact tests passed, including independently
observed stages, checked edge identity, successful saved operands across
writes and bottom from a saved minimum. Clippy passed.
All 584 scalar fact tests passed. They cover unavailable projection, scope and
operation evidence, dependent overflow, stale signed widths and exact observation
and bottom publication budgets. Clippy passed.
The native fixture uses a saved representable value before a write to the
minimum, then an immutable copy of the minimum after another write. In debug
and release it matched the expected output and P002. The adjacent unary cases
passed and both proof fixtures returned their pinned B001.
The conformance catalog validates 550 fixtures and 37 reference records.

## Next steps

1. Update compiler documentation and run the full repository gate.

## Validation

All 578 scalar fact tests passed. They cover all signed widths, mixed sets,
saved values, unreachable successors, proof-dependent control and exact budgets.
The saved runtime result and P002 overflow, constant E107 and adjacent unary
cases passed in both profiles. Both integer guard proof fixtures returned their
pinned B001. The catalog validates 549 fixtures and 37 reference records.

The full gate passed all 14 groups on LLVM/Clang/LLD/ar 23.1.5 and Rust 1.100.1.
It passed 3,971 library tests and 925 native tests. In debug and release,
528 required conformance cases passed, 21 pinned gaps remained and zero failed.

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
