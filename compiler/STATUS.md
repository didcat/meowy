# meowy compiler handoff

## Nullable scalar function results

The active slice qualifies a completed direct call from its checked result
type. A nullable boolean or integer must retain its full declared domain and
a fresh call-site origin through a dispatch receiver. A missing argument
history or a stopped call cannot supply a receiver value.

Invocations and retained signatures now distinguish a nullable boolean and
every supported integer width and signedness. Call effects and checked HIR
use that same fixed-size result shape. Other unions retain their member count.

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

1. Publish the declared domain in [call result observations](src/check/dependencies/edges/forward/facts/observations/call_results.rs)
   and snapshots. Verify fresh origins, argument and entry control, mixed
   unions, stopped inputs and exact budgets.
2. Exercise calls as dispatch receivers in the checker and source conformance
   in debug and release. Update the evidence and run the full repository gate.

## Validation

All 3,862 library tests pass, including rejection of same-count substitutions
at invocation capture, HIR replay and result-only call effects. Receiver tests
cover known-null, present and joined values,
all supported integer widths, exact work and storage limits, stopped arguments,
and the last read before a panic. Unsupported unions and missing input histories
remain unknown. Root entry qualification requires a direct, initialized stopping
dispatch and preserves the existing stopped binary-operand boundary.

Both nullable dispatch fixtures and four existing dispatch cases passed in debug
and release. After source writes, the normal case prints `absent` for the null
path, `255` for the present path and `false` for the boolean. The stopped case
prints `-128` and exits with status 1 and panic P006.
The conformance catalog check passed for all 525 fixtures.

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
