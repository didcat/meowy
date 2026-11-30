# meowy compiler handoff

## Nullable scalar dispatch receivers

The compiler tracks null, booleans, supported integers and nullable forms of
those booleans and integers as dispatch receivers. Each `$` read keeps the
domain and origin saved at initialization, including after a write to the
source. The checked receiver type preserves integer width and signedness.
The body's emission determines the dispatch result.

When a direct dispatch statement stops its enclosing program or function,
the compiler can retain reads before the panic. An input that stops before
initialization has no receiver or dispatch result.

## Next steps

1. Link the structural evidence for nullable dispatch in the conformance
   inventory and describe the supported receivers in the compiler notes.
2. Run the full repository gate and update the project handoff.

## Validation

All 3,859 library tests pass. They cover known-null, present and joined values,
all supported integer widths, exact work and storage limits, stopped arguments,
and the last read before a panic. Unsupported unions and missing input histories
remain unknown. Root entry qualification requires a direct, initialized stopping
dispatch and preserves the existing stopped binary-operand boundary.

Both nullable dispatch fixtures and four existing dispatch cases passed in debug
and release. The normal case prints the saved null, `255` and `false` values
after source writes. The stopped case prints `-128` and exits with P006.
The conformance catalog check passed for all 525 fixtures.

The preceding full gate passed all 14 checks on LLVM/Clang/LLD/ar 23.1.5 and Rust 1.100.0.
Conformance passed 504 required cases in both profiles, with 19 pinned gaps and
zero failures. Human review of the scalar analysis remains open.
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
