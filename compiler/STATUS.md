# meowy compiler handoff

## Projected nullable conversions

The checker records the exact primary and nullable target for null, boolean and
all supported integer widths. For eligible immutable record layouts, it qualifies
the original Projection → Operation → Normal edges independently. The result
keeps the saved primary's domain, origin and control across copies and later
writes. Call arguments consume the saved value. Calls keep their declared results.

A missing history leaves the value unavailable. A known unreachable state yields
bottom. Stopped paths publish no result. Broader layouts and record-valued
dispatches still lack qualified primary histories. The
[foundation guide](docs/FOUNDATION.md) describes the implemented transfers.

## Next steps

1. Pin the missing history for one dispatch whose body emits a record with an
   immutable scalar primary. Start at `scalar_scope_type` and reuse the checked
   receiver, body and result slot from `dispatch_primary_slot`.
   [Scope eligibility](src/check/dependencies/edges/forward/facts/observations/scopes/primary.rs)
   · [Dispatch primary lookup](src/check/dependencies/edges/forward/consumers/dispatch/primary.rs)
2. Validate receiver and body completion independently, including stopped paths
   and a later write to the source. Establish the saved domain and origin before
   connecting a dispatch primary to scalar conversions. Run the library tests and
   the full compiler gate for that slice.

## Validation

All 35 tests selected by `cargo test --manifest-path compiler/Cargo.toml --lib conversions::`
pass. They cover saved values and origins, independent stages, missing and stale
histories, control and exact work/payload limits. Twelve structural evidence links
cover the new graph and snapshot tests. A native example printed the saved integer
`7`, the updated local `9`, the record tag `true`, the null branch `empty`, and
the saved boolean `false` in debug and release.

All 14 repository checks passed on LLVM/Clang/LLD/ar 23.1.5 and Rust 1.100.0.
The 19 pinned conformance gaps and human review of the scalar analysis remain open.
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
