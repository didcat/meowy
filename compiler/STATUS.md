# meowy compiler handoff

## Projected nullable conversions

The active milestone tracks an immutable record's saved null, boolean or
integer primary through conversion to a compatible nullable scalar. Completion
requires the checked source and target types, independent projection, operation
and result observations, and a result carrying the saved domain and origin.
Unknown histories stay unavailable. Known unreachable states retain bottom.

Projected Forward results and non-projecting nullable conversions already have
structural coverage. The former use a saved primary without a storage version.
The latter can retain a scalar local and its version. A projected conversion
must read the projection's history even when the source was an immutable copy.
Expected coercions now retain the exact nullable pair. Capture, replay and effect
reports validate the source against the checked primary, including integer width
and signedness. Composed emissions continue to forward whole records.

## Next steps

1. Qualify the conversion operation after an eligible projection in
   `facts/observations/wrappers`. Test independent stages, original edges and budgets.
2. Connect the observed result and publish the projection's saved value in
   `state/snapshots/expressions/conversions.rs`. Test stopped paths, saved copies,
   missing or incompatible histories and exact publication limits.
3. Update the [foundation guide](docs/FOUNDATION.md) and structural evidence.
   Run focused Rust tests after each slice and `make test` across the series.
   Preserve required source outcomes and the existing capability exceptions.

## Validation

The projected capture test reproduced the missing descriptor before the change.
All 124 tests selected by `cargo test --manifest-path compiler/Cargo.toml --lib coercions::`
pass, including all supported integer widths, boolean, null and stale report data.
The last full repository gate was `make test LOG_DIR=build/verification-projected-forward`.
All 14 groups passed, including 3,797 library tests, 925 native tests and 86 Python
tests. Source conformance had 501 required passes, 19 pinned gaps and zero failures
across debug and release. Projected result histories await validation.
The current host matches the LLVM/Clang/LLD/ar 23.1.5 pin and runs
Rust 1.100.0.

## Numeric shadowing implementation

A bound numeric root selects a member. An unbound root permits decimal fallback.
The [numeric guide](docs/NUMBERS.md) covers digit-leading names and the literal
escape. Both compiler profiles and editor suites cover this behavior.

## Still outside this compiler

- Complete transitive proof dependencies and per-query E225 qualification.
  Restart headers/backedges, termination dependence, broader record layouts,
  alias and dispatch histories, arithmetic and callee summaries remain open.
  Descriptor construction and type inspection must use the retained logical
  budgets before proof queries and flags can be enabled.
- General required evaluation, generic specialization, mixed union subtraction,
  first-class metatypes, package/manifest resolution, public FFI and broader
  ownership and deferred cleanup remain open.
- Full library, public artifact/replay and LSP support, minimum-platform and
  distribution qualification, and human release acceptance remain open.

[Project handoff](../STATUS.md) · [Compiler plan](../COMPILER.md) ·
[Proof contract](../docs/reference/stdlib/proof.md)
