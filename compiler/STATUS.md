# meowy compiler handoff

## Nullable integer equality

Direct `==` and `!=` retain the width and signedness of a nullable integer
on both sides. Two independent operands can compare equal if they share an
integer or both admit null. Null paired with a present integer compares
unequal. A shared origin permits only matching alternatives.

Each comparison uses the values saved when its operands completed. A write
during the right operand preserves the earlier read. Missing histories remain
unknown, and a stopped operand produces no comparison result.

## Next steps

1. Update the foundation documentation for nullable integer equality.
2. Run `make test LOG_DIR=build/verification-nullable-integer-equality`.

## Validation

All 3,896 library tests passed. Coverage includes every integer width, both
union member orders, stale signedness and width, known null, disjoint numbers
with a shared null alternative, source writes, and exact work and storage
limits. The two new fixtures passed in debug and release. They cover null,
zero, the signed 64-bit minimum, and E222 for incompatible nullable integer
types. The catalog validates all 535 fixtures and 37 reference records.
The prior non-null integer slice received human review. The nullable
slice awaits the full gate and human review. [Project verification](../STATUS.md#verification)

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
