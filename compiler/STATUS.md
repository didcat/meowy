# meowy compiler handoff

## Boolean equality

The scalar analysis evaluates direct `==` and `!=` on booleans and nullable
booleans from the values saved when each operand completed. Two copies of
one call result share an origin and compare equal. Separate calls admit
every pair in their declared domains. A right-hand write preserves the
earlier left-hand value.

Each nonempty comparison result has a fresh origin. Missing operand histories
leave the result unknown. An unreachable comparison has no values, and a
stopped operand produces no comparison result. Dependence on either operand
or enclosing control propagates to a guard.

## Next steps

1. Run `make test LOG_DIR=build/verification-boolean-equality` across the series.
2. For direct non-null integer `==` and `!=`, use the checked operand width
   and signedness and the existing [integer domain](src/check/dependencies/edges/forward/facts/domain/integers.rs).
   Test singleton, disjoint and overlapping set/interval pairs and shared origins.

## Validation

All 3,881 library tests passed. Structural tests cover every pair of
boolean/null domains, stale type and point identities, partial observations,
saved reads across writes, guard dependence and exact work and storage limits.
The three new fixtures passed in debug and release. They pin the output across
a right-hand write, the P006 panic after `left` and `stop`, and E222 for
incompatible two-member unions. The regenerated catalog validates 530 fixtures.
The runtime and sanitizer checks passed. Clippy passed for all targets with
warnings denied after correcting helper visibility. The full gate rerun and
human review are pending.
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
