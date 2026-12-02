# meowy compiler handoff

## Non-null integer equality

Direct `==` and `!=` use the saved operand domains for matching signed or
unsigned 8-, 16-, 32- and 64-bit integers. Finite sets retain their gaps.
Intervals use inclusive endpoints. Copies of one call result share an origin,
while independent calls admit every pair in their declared domains.

A write in the right operand preserves the earlier left-hand read. A stopped
operand produces no comparison result. An unreachable comparison has no
values, and missing histories leave its result unknown. The boolean and
nullable boolean comparison rules continue to use the same evaluation order.

## Next steps

Direct nullable integer equality is the active milestone. Binary capture now
retains width and signedness in either member order. Stopped operands and
same-count substitutions have regression coverage. All 3,890 library tests
passed. The comparator now admits null/null pairs for either origin and
mixed null/integer pairs for independent origins. All 15 focused equality
tests passed, including an enumeration of every subset of null and three
integers. Next, enable the checked observations and verify saved histories.

1. Retain the exact width and signedness of nullable integer operands in
   [binary type metadata](src/check/dependencies/binaries/types.rs).
   Test substitutions that preserve the number of union members.
2. Extend [equality snapshots](src/check/dependencies/edges/forward/facts/state/snapshots/expressions/equality.rs)
   to compare null alongside the admitted integers. Check known-null,
   possibly-null and disjoint non-null domains, shared origins and budgets.

## Validation

All 3,889 library tests passed. Integer comparison tests cover all supported
widths, sparse joins, operand writes, stopped and missing histories, and exact
work and storage limits. The source fixtures exercise adjacent maximum-width
unsigned values, P002 for a right-hand underflow and E213 for mixed signedness.

All 14 repository checks passed on LLVM/Clang/LLD/ar 23.1.5 and Rust 1.100.1.
In debug and release, 514 required conformance cases passed, with 19 pinned
gaps and zero failures. Human review of the scalar analysis remains open.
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
