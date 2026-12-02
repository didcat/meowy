# meowy compiler handoff

## Nullable scalar function results

The invocation, retained signature, checked call expression and call effect agree
on the nullable member, including integer width and signedness. A normally
observed result carries the full declared domain and a fresh call-site origin.
Independent results require known argument and entry control. Other unions
retain their member count and have no scalar result fact.

A `$` read keeps the domain and origin saved at receiver initialization. Nested
calls preserve distinct origins even across writes to their argument local.
A stopped argument prevents the call and dispatch. A panic inside an initialized
dispatch can still leave earlier reads available.

## Boolean equality implementation and commit plan

1. Distinguish nullable booleans from other two-member unions in binary capture
   and report validation. Test same-count substitutions and stopped operands.
2. Qualify the observed operand, operation and result edges for direct boolean
   equality. Test partial reports, mismatched edges and exact budgets.
3. Publish the comparison from the two saved operand domains and origins.
   Exercise direct copies, independent calls, writes, unknown and stopped
   histories, control dependence and storage limits.
4. Pin observable source behavior in debug and release, update the evidence
   and run the complete repository gate.

## Next steps

Binary capture and effect reports now retain nullable booleans as a distinct
class. Both operand substitutions and either stopping position have regression
coverage. All 3,870 library tests passed.

Direct equality verifies the four ordered graph edges and qualifies operation
and result observations independently. All 3,872 library tests passed,
including partial stages, corrupt edges and the exact work boundary.

Direct boolean and nullable boolean comparisons publish a fresh boolean result.
Two reads with a shared origin compare only matching alternatives. Separate
calls compare all admitted pairs. All 3,875 library tests passed, including
every boolean/null domain combination and a write inside the right operand.

Check guard consumption, missing and stopped histories, corrupt observations
and one-short work/storage budgets. Then run the source fixtures and full gate.

## Validation

All 3,868 library tests passed. Structural tests cover same-count type
substitutions, all supported widths, fresh and copied origins, missing and
stopped inputs, mixed unions, argument and entry dependencies, and exact
work and storage limits.

Both new fixtures and both existing nullable receiver fixtures passed in debug
and release. Nested calls print `second absent` and retain the outer `-128`.
The stopped argument prints `first` and `stop`, then exits with status 1 and
panic P006. The regenerated catalog validates all 527 fixtures and 37 reference
coverage records.

All 14 repository checks passed on LLVM/Clang/LLD/ar 23.1.5 and Rust 1.100.1.
Conformance passed 508 required cases in debug and release, with 19 pinned
gaps and zero failures. Human review of the scalar analysis remains open.
[Full gate results](../STATUS.md#verification)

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
