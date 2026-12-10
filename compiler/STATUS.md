# meowy compiler handoff

## Non-null integer ordering

Direct `<`, `<=`, `>` and `>=` should classify the boolean outcomes of two
completed operands of the same integer type. Independent operands admit all
pairs. A shared origin admits only equal pairs in the intersection. The
analysis must respect the work budget and each operand's evaluation time.
The integer domain now classifies equality and strict ordering. The eight
integer-domain tests passed, including exhaustive small pairs, extreme
endpoints, noncanonical operands and exact work limits.
All four operators have the same direct graph edges as equality. Four
observation tests passed, including rejection of a stale right-operand edge.
The conformance inventory validates the relocated observation evidence.
The [comparison evaluator](src/check/dependencies/edges/forward/facts/state/snapshots/expressions/comparisons.rs)
maps the four ordered predicates to strict comparisons or their complements.
All 172 expression snapshot tests passed. They cover scalar type checks,
inclusive endpoints and empty same-origin intersections. Capture still
selects only equality until ordered binary effects are connected.

## Next steps

1. Qualify matching integer operands, evaluate each operator on the saved
   values, and verify guards, right-hand writes, stopped operands and exact budgets.
2. Pin source execution and type rejection in the conformance catalog, verify
   both profiles and regenerate coverage. Document the analysis boundary and
   run the full repository gate.

## Validation

All 3,896 library tests passed. Coverage includes every integer width, both
union member orders, stale signedness and width, known null, disjoint numbers
with a shared null alternative, source writes, and exact work and storage
limits. The two new fixtures passed in debug and release. They cover null,
zero, the signed 64-bit minimum, and E222 for incompatible nullable integer
types. The catalog validates all 535 fixtures and 37 reference records.

All 14 repository checks passed on LLVM/Clang/LLD/ar 23.1.5 and Rust 1.100.1.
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
