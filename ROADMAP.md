# meowy roadmap

This roadmap tracks progress toward `v0.0.1`, the first full release.
[STATUS.md](STATUS.md) records the current handoff, blockers and verification.
[COMPILER.md](COMPILER.md) describes the implementation plan. The
[language reference](docs/README.md) defines the release scope and behavior.

`- [?]` marks active work, `- [x]` marks done work and `- [ ]` marks todo work.
A done marker covers the scope named on that item, including bootstrap and
prototype milestones.

## Compiler bootstrap

- [x] Check UTF-8 source with retained byte spans, lexer trivia, compact syntax, ordinary name resolution and structured bootstrap diagnostics. [Compiler](compiler/README.md#implemented-language)
- [x] Implement bootstrap scalar values, checked arithmetic, short-circuit logic, numeric names and `core.literal`. [Compiler](compiler/README.md#implemented-language) · [Numeric names](compiler/docs/NUMBERS.md)
- [x] Implement bootstrap blocks, emissions, record composition, dispatch, nullable unions, narrowing, direct functions, recursion, `leave` and `restart`. [Compiler](compiler/README.md#implemented-language)
- [x] Build and run standalone Linux x86-64 executables with the pinned LLVM toolchain and debug and release checks. [Build instructions](compiler/README.md#build-and-run)
- [ ] Complete and qualify the documented syntax, type and control-flow rules, including callable captures, mixed union subtraction and remaining restart behavior. [Syntax](docs/reference/syntax.md) · [Types](docs/reference/types.md) · [Blocks](docs/reference/values-and-blocks.md)

## Scalar analysis, required evaluation and proof

- [x] Evaluate supported computed types using required integer, boolean and record expressions. [Computed types](compiler/docs/COMPUTED_TYPES.md)
- [x] Retain proof revision metadata, opaque descriptor aliases and deferred query checks in the bootstrap. [Proof foundations](compiler/docs/FOUNDATION.md#proof-revision-metadata)
- [x] Analyze bootstrap scalar storage, saved record primaries, nullable call results and saved dispatch receivers. [Compiler handoff](compiler/STATUS.md)
- [x] Qualify bootstrap scalar equality, non-null integer ordering, stable guard refinement and compound guard histories. [Compiler handoff](compiler/STATUS.md#scalar-guard-refinement)
- [x] Qualify bootstrap direct and projected boolean negation, signed negation, integer complement and binary bitwise operations. [Compiler handoff](compiler/STATUS.md#boolean-negation) · [Binary bit operations](compiler/STATUS.md#binary-bit-operations)
- [x] Qualify direct checked integer addition, including saved operands, clipped results and the checked completion edge. [Compiler handoff](compiler/STATUS.md#direct-checked-integer-addition)
- [x] Qualify direct checked integer subtraction, including ordered differences, clipped interval hulls and all-overflow completion. [Compiler handoff](compiler/STATUS.md#direct-checked-integer-subtraction)
- [x] Qualify direct checked integer multiplication, including full-width unsigned products and the checked completion edge. [Compiler handoff](compiler/STATUS.md#direct-checked-integer-multiplication)
- [x] Qualify direct checked integer division, including finite quotients, interval fallback and the checked completion edge. [Compiler handoff](compiler/STATUS.md#direct-checked-integer-division)
- [x] Qualify direct checked integer remainder, including signed results, interval fallback and the checked completion edge. [Compiler handoff](compiler/STATUS.md#direct-checked-integer-remainder)
- [x] Qualify projected checked integer addition across saved primaries and the checked completion edge. [Compiler handoff](compiler/STATUS.md#projected-checked-integer-addition)
- [x] Qualify projected checked integer subtraction, including ordered operands, clipped hulls and checked overflow. [Compiler handoff](compiler/STATUS.md#projected-checked-integer-subtraction)
- [x] Qualify projected checked integer multiplication, including saved operands, clipped hulls and full-width unsigned products. [Compiler handoff](compiler/STATUS.md#projected-checked-integer-multiplication)
- [x] Qualify projected checked integer division, including ordered operands, interval fallback and checked completion. [Compiler handoff](compiler/STATUS.md#projected-checked-integer-division)
- [x] Qualify projected checked integer remainder, including signed results, interval fallback and zero-divisor completion. [Compiler handoff](compiler/STATUS.md#projected-checked-integer-remainder)
- [x] Qualify contextual numeric literal widths beside directly emitted inline right primaries. [Compiler handoff](compiler/STATUS.md#inline-right-primary-literal-widths)
- [x] Qualify contextual numeric literal widths for agreeing conditional primary emissions. [Compiler handoff](compiler/STATUS.md#conditional-inline-primary-literal-widths)
- [x] Qualify contextual numeric literal widths for bare and self-targeted primaries in labeled inline blocks. [Compiler handoff](compiler/STATUS.md#labeled-inline-primary-literal-widths)
- [x] Evaluate integer bit operations in ordinary list capacities. [Compiler handoff](compiler/STATUS.md#bit-operations-in-list-capacities)
- [x] Check and evaluate parameterized type constructors with type and integer arguments. [Type helpers](docs/reference/compile-time.md#type-values-and-user-helpers) · [Compiler handoff](compiler/STATUS.md#type-constructors)
- [x] Qualify zero-argument type constructors and reject direct debug effects in type helpers. [Purity](docs/reference/compile-time.md#purity) · [Compiler handoff](compiler/STATUS.md#type-constructors)
- [x] Evaluate nested control scopes in type helpers under the required step budget. [Budgets](docs/reference/compile-time.md#evaluation-budgets) · [Compiler handoff](compiler/STATUS.md#type-helper-control)
- [x] Instantiate local structural type aliases with multiple type parameters. [Generic type declarations](docs/reference/types.md#generic-type-declarations) · [Compiler handoff](compiler/STATUS.md#generic-type-aliases)
- [x] Check and specialize direct generic functions with positional type parameters and structural results. [Direct generic functions](compiler/docs/COMPUTED_TYPES.md#direct-generic-functions)
- [x] Check per-parameter copying and transfer capabilities for structural aliases and direct functions. [Capability checks](compiler/docs/COMPUTED_TYPES.md#copying-and-transfer-constraints)
- [x] Check direct generic callbacks, function-item purity and immutable scalar captures. [Callbacks and scalar captures](compiler/docs/COMPUTED_TYPES.md#callbacks-and-scalar-captures)
- [ ] Complete remaining arithmetic transfers, restart headers, alias and composition histories, and callee summaries. [Compiler handoff](compiler/STATUS.md#still-outside-this-compiler)
- [ ] Complete required evaluation, purity and effect checks, generic specialization, first-class metatypes and logical work accounting. [Required evaluation](docs/reference/compile-time.md)
- [ ] Qualify executable `proof` queries, transitive proof dependencies, per-query E225 and proof acceptance obligations. [Proof contract](docs/reference/stdlib/proof.md) · [Obligation map](docs/conformance/proof-obligations.json)
- [ ] Complete human review of the scalar analysis slices. [Compiler handoff](compiler/STATUS.md#validation)

## Ownership and cleanup

- [x] Qualify the borrow syntax migration across source, native regressions and editors. [Borrow syntax](compiler/docs/BORROW_SYNTAX.md)
- [x] Implement bootstrap shared and exclusive borrow cases for locals, fields and list elements, including last use, reborrows and bounded return contracts. [Compiler](compiler/README.md#implemented-language)
- [x] Qualify bootstrap static heap handles and allocator return bounds. [Heap values](compiler/docs/FOUNDATION.md#static-heap-values) · [Allocator bounds](compiler/docs/ALLOCATOR_BOUNDS.md)
- [x] Exercise private native cleanup and ownership primitives, generated cleanup calls and bounded panic snapshots. [Cleanup bridge](runtime/GENERATED_CLEANUP.md) · [Panic outcomes](compiler/docs/PANIC_OUTCOMES.md)
- [ ] Complete owned-resource analysis, partial moves, owned temporaries and callable captures. [Memory](docs/reference/memory.md) · [Owning HIR](compiler/docs/OWNING_HIR.md)
- [ ] Generate automatic cleanup for completion, early exits, restart, panic and cancellation, including partial initialization and cleanup failures. [Owning HIR](compiler/docs/OWNING_HIR.md)
- [ ] Implement deferred-action registration, lifetime checking and exit-path lowering. [Deferred actions](docs/reference/values-and-blocks.md#deferred-actions)

## Tasks and runtime

- [x] Exercise native prototypes for guarded stacks, worker-pinned contexts, bounded scheduling, owned payloads and explicit child joins and scope closing. [Runtime](runtime/README.md)
- [ ] Qualify DWARF unwinding, task-root panic handling and cleanup after suspension. [Runtime plan](COMPILER.md#prove-the-runtime-before-it-gets-comfortable)
- [ ] Lower source task starts, joins and bounded groups with capture and result ownership. [Tasks](docs/reference/tasks-and-channels.md)
- [ ] Implement cooperative cancellation, deadlines and automatic scope-exit joins before captured storage is destroyed. [Task lifecycle](docs/reference/tasks-and-channels.md#deadlines-and-cancellation) · [Scope exit](docs/reference/tasks-and-channels.md#scope-exit)
- [ ] Implement channels, backpressure, timers and OS readiness integration. Qualify exhaustion and cleanup under controlled schedules. [Channels](docs/reference/tasks-and-channels.md#channels) · [Runtime plan](COMPILER.md#prove-the-runtime-before-it-gets-comfortable)

## Modules, packages and native builds

- [x] Check bounded relative file graphs with bootstrap imports, exports, type identities and initialization order. [File modules](compiler/docs/MODULES.md)
- [x] Check local project selection, immutable settings, aliases, entry status and root facades in both profiles. [Local projects](compiler/docs/MODULES.md#local-projects)
- [x] Resolve local path packages with independent aliases, shared diamonds, entry isolation and offline source fixtures. [Path packages](compiler/docs/MODULES.md#path-packages)
- [x] Verify cached Git packages and resolve or update the root lock offline, including shared requests and safe replacement. [Offline dependencies](compiler/docs/MODULES.md#offline-dependencies)
- [x] Resolve immutable manifest bindings in package exports with lexical scope, privacy and required evaluation budgets. [Manifest values](compiler/docs/MODULES.md#manifest-values-in-exports)
- [x] Evaluate pure manifest helpers for scalars, records and lists with shared budgets and effect checks. Support private calls from exported functions. [Manifest helpers](compiler/docs/MODULES.md#manifest-helpers) · [Required evaluation](docs/reference/compile-time.md#required-evaluation-and-staging)
- [?] Complete project manifests, package resolution, revision identity, root lock authority and offline content verification. [Package build graphs](docs/reference/packages-and-builds.md) · [Compiler handoff](compiler/STATUS.md#project-loading)
- [ ] Implement public fixed-signature C adapters and qualify scalar, record and indirect-return cases against separately compiled fixtures. [Native ABI](docs/reference/native-abi.md)
- [ ] Qualify transitive native inputs, explicit build policies, reachability, reproducibility and ELF-derived build reports. [Build graphs](docs/reference/packages-and-builds.md) · [Build policy](docs/reference/optimization.md)

## Standard library

- [x] Execute the numeric, boolean and null forms of `core.literal`, bootstrap debug output and panic, and `bits.and`, `bits.or`, `bits.xor` and `bits.not`. [Compiler](compiler/README.md#implemented-language)
- [x] Implement bootstrap inline bounded lists of supported copyable elements, including indexing, length and addition. [Compiler](compiler/README.md#implemented-language)
- [x] Implement checked integer shifts for `bits.shl` and `bits.shr`. [Numeric utilities](docs/reference/stdlib/text-and-data.md#numeric-conversions-and-shifts) · [Compiler handoff](compiler/STATUS.md#integer-shifts)
- [ ] Complete the foundation APIs for memory, aggregate ownership, errors, explicit erasure and conversions. [Storage APIs](docs/reference/stdlib/memory.md) · [Errors](docs/reference/stdlib/errors.md) · [Numeric utilities](docs/reference/stdlib/text-and-data.md#numeric-conversions-and-shifts)
- [ ] Complete bytes, strings, Unicode, formatting, math, randomness, encoding and hashing. Pin the applicable rule data and algorithms. [Text and data](docs/reference/stdlib/text-and-data.md)
- [ ] Complete collections and iteration, including arrays, views, vectors, maps and sorting. [Collections](docs/reference/stdlib/collections.md)
- [ ] Implement typed and dynamic JSON, including bounded decoding and streaming encoding. [JSON](docs/reference/stdlib/json.md)
- [ ] Implement I/O, paths, files, environment and processes with explicit ownership and progress reporting. [System APIs](docs/reference/stdlib/io-and-system.md)
- [ ] Implement and qualify direct address, DNS, TCP and UDP APIs, then capability-typed peers, transport adapters and lifecycle. [Networking](docs/reference/stdlib/net.md) · [Integration order](COMPILER.md#standard-library-tools-and-failures-share-the-compiler)
- [ ] Qualify TLS and HTTP composition, then typed endpoints, routers and schema agreement. [TLS](docs/reference/stdlib/tls.md) · [HTTP](docs/reference/stdlib/http.md)
- [ ] Implement durations, dates, time zones and calendars with pinned rule data. [Time and date](docs/reference/stdlib/time-and-date.md) · [Calendars](docs/reference/stdlib/calendars.md)
- [ ] Implement the testing and CLI libraries and exercise their complete worked projects. [Testing](docs/reference/stdlib/testing.md) · [CLI library](docs/reference/stdlib/cli.md)

## Developer tools and documentation

- [x] Provide bootstrap `check`, `build` and `run`, with structured bootstrap diagnostics and safe output replacement. [Compiler CLI](compiler/README.md#cli-behavior)
- [x] Provide checked documentation attachment, links, signatures and standalone `doc check` and `doc build`. [Documentation slice](COMPILER.md#documentation-completion-slice)
- [x] Provide Vim and Neovim detection, highlighting and regression checks for supported syntax. [Editor support](editor/nvim/README.md)
- [x] Maintain the source conformance runner, pinned gap tracking and static artifact-schema checks. [Verification](tools/README.md) · [Coverage](docs/conformance/COVERAGE.md)
- [ ] Complete package-wide documentation commands, assets, public indexes and editor integration. [Documentation](docs/reference/documentation.md)
- [ ] Implement the release CLI and test runner, shared diagnostics, reviewed repairs and safe application of fixes. [CLI](docs/cli/README.md) · [Diagnostics](docs/reference/diagnostics.md)
- [ ] Implement language-server analysis and gatostyle layout and semantic checks using shared compiler evidence. [Language server](docs/reference/lsp.md) · [gatostyle](docs/guide/gatostyle.md)
- [ ] Qualify public artifact readers and writers, relocatable failure capsules, runtime recording and replay with divergence checks. [Artifact formats](docs/reference/artifact-formats.md) · [Recording](docs/reference/replay-recording.md)

## Release qualification

- [ ] Close pinned gaps and pass strict debug and release conformance, worked projects, standard library tests and end-to-end tool workflows. [Coverage](docs/conformance/COVERAGE.md) · [Release gates](COMPILER.md#build-in-slices-with-observable-gates)
- [ ] Qualify the backend, ABI, cleanup and unwind matrix. Exercise fuzz targets and failure cases for the parser, evaluator, artifact readers and replay. [Release gates](COMPILER.md#build-in-slices-with-observable-gates)
- [ ] Verify the supported ELF, linkage, LTO and debug configurations. Measure footprint and test constrained deployment on the minimum Linux kernel 5.4, glibc 2.31 and baseline x86-64 profile. [Target profile](docs/reference/target-profile.md) · [Build policy](docs/reference/optimization.md)
- [x] Verify clean offline host bootstrap assembly, descriptor integrity and locked execution after relocation. [Bootstrap bundle](tools/README.md#offline-bootstrap-bundle)
- [?] Assemble the pinned, offline distribution with its compiler, linker, runtime, library, rule data and sysroot. Verify clean rebuilds and the distribution descriptor. [Target profile](docs/reference/target-profile.md)
- [ ] Complete human release acceptance for `v0.0.1`. [Release gates](COMPILER.md#build-in-slices-with-observable-gates)
