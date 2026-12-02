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

Non-null integer domains now compute possible equality and inequality across
sparse sets and inclusive intervals. Signedness and width constrain each
operand. All 3,885 library tests passed, including enumeration, endpoint and
exact work checks. Direct integer equality now reaches guards, calls and
short-circuit results. Its integration commit includes both consumers of the
shared eligibility predicate and the five suites that previously used
integer equality as an unknown input. Splitting that switch would leave
inconsistent consumers or failing expectations. All 3,885 library tests
passed after integration. Next, exercise saved call results and writes at
each integer width, then complete conformance and the full repository gate.

1. For non-null integer equality, determine which pairs can match using the
   existing [sets and intervals](src/check/dependencies/edges/forward/facts/domain/integers.rs).
   Check sparse sets, interval endpoints, shared origins and bounded work.
2. Apply those results to direct `==` and `!=` with matching integer width
   and signedness in [scalar snapshots](src/check/dependencies/edges/forward/facts/state/snapshots/expressions.rs).
   Exercise copies, independent calls and a stopped right operand.

## Validation

All 3,881 library tests passed. Structural tests cover every pair of
boolean/null domains, stale type and point identities, partial observations,
saved reads across writes, guard dependence and exact work and storage limits.
The three new fixtures passed in debug and release. They pin the output across
a right-hand write, the P006 panic after `left` and `stop`, and E222 for
incompatible two-member unions. The regenerated catalog validates 530 fixtures.
All 14 repository checks passed on LLVM/Clang/LLD/ar 23.1.5 and Rust 1.100.1.
Conformance passed 511 required cases in debug and release, with 19 pinned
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
