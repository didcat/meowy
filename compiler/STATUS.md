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

1. Run the new source fixtures for copies, independent calls, operand order
   and incompatible union types in debug and release.
2. Update the conformance evidence and foundation documentation, then run
   the full repository gate.

## Validation

All 3,881 library tests passed. Structural tests cover every pair of
boolean/null domains, stale type and point identities, partial observations,
saved reads across writes, guard dependence and exact work and storage limits.
The last full repository gate covers nullable calls. The equality gate and
human review are pending. [Project verification](../STATUS.md#verification)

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
