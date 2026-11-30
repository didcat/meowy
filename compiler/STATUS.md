# meowy compiler handoff

## Nullable scalar dispatch receivers

A completed dispatch with a null, boolean or supported integer receiver now
publishes the scalar or nullable value emitted by its body. Each `$` read uses the
receiver saved at initialization. A later write to the original local preserves
that value. Reads reached before a panic retain their histories.
An empty body yields null at its own dispatch point. A conditional emission can
join its saved domain with null when both paths complete.

The dispatch operation now keeps the checked binding's scalar type, including
the nullable member, integer width and signedness. The receiver index checks it
against the program local. Each dispatch effect retains the same descriptor.
Reached `$` reads preserve the saved null, present or joined domain, origin and
control. A completed dispatch uses its body's emission; an input that stops
before initialization supplies no receiver read or result.

## Next steps

1. Preserve control at a checked, nonreturning function or program entry with
   no predecessors. Its absent result slot currently hides a saved read before
   a panic. Verify missing evidence, bottom and restart inputs separately.
   [Entry snapshots](src/check/dependencies/edges/forward/facts/state/snapshots.rs)
2. Pin observable nullable dispatch behavior in source conformance, run both
   compiler profiles and the full repository gate, then update the project handoff.

## Validation

All 3,856 library tests pass, including exact work and storage budgets and all
nine nullable boolean/integer parameter domains. An unconditional panic in the
enclosing body still loses the entry control. Tests distinguish nullable booleans
and bytes from mixed or wider unions and exclude reads after a panic.
The compiler rejects inconsistent receiver types,
stale source identities and impossible completion reports before publishing a
value. The required `dispatch_scalar_result` case printed the nested receiver
`13`, saved value `7` and updated local `11` in debug and release. The two
stopped dispatch fixtures and the saved record receiver fixture also passed.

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
