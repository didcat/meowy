# meowy compiler handoff

## Integer guard refinement

A direct comparison against a compatible constant narrows a stable non-null
integer local on both branches. All six operators work in either operand
order. Finite sets stay exact. An interior exclusion preserves a larger
interval. The constant is traced to a checked literal through transparent
wrappers, immutable initializers or a single block emission.

The saved read must still identify the local after the other operand
finishes. A known version survives unrelated writes. A merged version
requires the same snapshot. Stored booleans and proof-dependent guards
supply no integer constraint.

Enclosing matchers use the right operand's completed state on `&&` true and
`||` false. That state carries the left refinement and any right-hand writes.
The final comparison applies to a stable current version. Transparent wrappers
and nested selections of the same kind preserve those histories. The other
edges currently use the logical result join.

## Logical outcomes with two paths

The active slice joins the qualified bypass and right operand histories for
`&&` false and `||` true. Verify exact sparse sets, single surviving paths,
right-hand writes and nested conditions. Missing or proof-dependent histories
must remain conservative. Guard metadata and branch publication must respect
the existing work and storage limits.
Integer refinement now computes an unpublished state and keeps it through the
existing direct transfer. All 26 branch regression tests passed, including
stale-version rejection and exact work and storage limits.
Outcome qualification now checks the bypass entry and normal ports and
retains only executable paths admitting the outcome. All 12 logical snapshot
tests passed, including one-path outcomes, missing rows and dependent controls.
Guard records now carry a selected state and its bypass alternatives for each
boolean outcome. Branch transfer narrows the terminal comparison and joins
from the innermost condition outward before publishing. All 533 scalar fact
tests passed, including sparse joins, mixed nesting and the retained guard
metadata budget. Formatting and Clippy passed.
All three joined-outcome boundary tests passed. They cover replacement
versions, writes to another local and missing live operands. One-short work
or storage leaves the snapshots intact. Exact budgets publish one result
after both joins.
The new native case matched stdout in debug and release, including continuation
after the conjunction's true arm leaves its scope. The earlier native guard
fixtures also passed. Both integer guard proof fixtures returned their pinned
B001 in both profiles.
The conformance catalog validates 544 fixtures and 37 reference records.

## Next steps

1. Update the compiler documentation, run the full repository gate and record
   its results in both handoffs.

## Validation

All 530 scalar fact tests passed, including exactly 0 through 9 on both selected
edges, writes, joins, control, stored flags and exact work and storage limits.
Both native integer guard fixtures matched stdout in debug and release. The
range and interior-exclusion proof fixtures returned the pinned B001 in both
profiles. The catalog validates 543 fixtures and 37 reference records.

The full gate passed all 14 groups on LLVM/Clang/LLD/ar 23.1.5 and Rust 1.100.1.
It passed 3,923 library tests and 925 native tests. In debug and release,
522 required conformance cases passed, 21 pinned gaps remained and zero cases
failed.

Nullable integer equality, non-null integer ordering and integer guard
refinement await human review.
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
