# meowy compiler handoff

## Nullable scalar function results

Invocations and retained signatures now distinguish a nullable boolean and
every supported integer width and signedness. Call effects and checked HIR
use that same fixed-size result shape. Other unions retain their member count.

Completed calls publish the full declared nullable domain with a fresh
call-site origin. Independent results require known argument and entry
control. A stopped argument prevents the call. Nested dispatch retains both
call origins independently across a write to their shared argument local.

## Qualified dispatch receivers

The compiler tracks null, booleans, supported integers and nullable forms of
those booleans and integers as dispatch receivers. Each `$` read keeps the
domain and origin saved at initialization, including after a write to the
source. The checked receiver type preserves integer width and signedness.
The body's emission determines the dispatch result.

When a direct dispatch statement stops its enclosing program or function,
the compiler can retain reads before the panic. An input that stops before
initialization has no receiver or dispatch result.

## Next steps

1. Update the compiler foundation's description of nullable call results.
2. Run `make test LOG_DIR=build/verification-nullable-call-results` across
   the complete series and record the outcome in both handoffs.

## Validation

All 3,867 library tests pass. Call tests cover same-count type substitutions,
all supported nullable types, fresh origins, argument/entry dependencies,
missing and stopped inputs, mixed unions, and exact work and storage limits.
Receiver tests cover known-null, present and joined values,
all supported integer widths, exact work and storage limits, stopped arguments,
and the last read before a panic. Unsupported unions and missing input histories
remain unknown. Root entry qualification requires a direct, initialized stopping
dispatch and preserves the existing stopped binary-operand boundary.
The additional nested-call receiver regression passed in isolation.

Both new fixtures and both existing nullable receiver fixtures passed in debug
and release. Nested calls print `second absent` and retain the outer `-128`.
The stopped argument prints `first` and `stop`, then exits with status 1 and
panic P006. The regenerated catalog validates all 527 fixtures and 37 reference
coverage records.

The previous receiver gate passed all 14 checks on LLVM/Clang/LLD/ar 23.1.5 and Rust 1.100.0.
Conformance passed 506 required cases in debug and release, with 19 pinned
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
