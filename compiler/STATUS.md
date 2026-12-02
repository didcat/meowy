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

1. Update the foundation documentation for integer equality.
2. Run `make test LOG_DIR=build/verification-integer-equality` across the series.

## Validation

All 3,885 library tests passed at integration. Four additional snapshot tests
passed for all supported widths, sparse joins, operand writes, stopped or
missing histories, and exact work and storage limits. The updated compiler
passed all three new fixtures in debug and release, including P002 for a
right-hand underflow and E213 for mismatched signedness. The regenerated
catalog validates 533 fixtures. The full gate and human review are pending.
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
