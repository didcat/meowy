# meowy compiler handoff

## Scalar guard refinement

A direct comparison against a compatible constant narrows a stable non-null
integer local on both branches. All six operators work in either operand
order. Finite sets stay exact. An interior exclusion preserves a larger
interval. The constant is traced to a checked literal through transparent
wrappers, immutable initializers or a single block emission.

The saved read must still identify the local after the other operand
finishes. A known version survives unrelated writes. A merged version
requires the same snapshot. Stored booleans and proof-dependent guards
supply no integer constraint.

Enclosing matchers join the qualified states for each compound outcome. On
`&&` false and `||` true, the skipped and evaluated paths can both contribute.
The evaluated path retains right-hand writes and applies a terminal comparison
to a stable current version. Transparent wrappers preserve nested histories.
Missing or dependent evidence remains conservative. Guard metadata and the
complete branch join share the existing work and storage limits.

A stable boolean read at the end of the evaluated path narrows its own cell
in the exact saved snapshot, including after versions merge. A stored flag
supplies its own boolean value. Earlier integer observations stay historical.
The refinement and subsequent join publish together within existing budgets.

## Boolean negation

Direct `!` preserves state through its observed operation. A qualified normal
result complements the saved operand's boolean domain and gives a live value
a fresh origin. Missing histories remain unavailable, bottom stays empty and
known proof dependencies propagate. Stage qualification and fact publication
share the scalar work and storage limits.

Projected `!` reads the saved step-zero boolean primary from an inline block or
eligible immutable record. Later writes to the source local preserve that
saved operand. Projection, operation and result each require independent
observations, and unavailable stages supply no operand or result domain.

## Signed integer negation

The checked result maps the saved non-null signed operand and omits its
minimum. Successful results retain the canonical set or interval with a fresh
origin. A known independent all-overflow input makes the normal successor
bottom. The operation retains its incoming state. Dependent overflow keeps
its control mark and an unavailable result. Result and successor publication
share the existing budgets.

Projected `-` uses the signed primary saved at step zero, including from an
inline emission or an eligible stored record. Later writes can change the
source while the saved domain determines checked completion. Projection,
operation and result are independently observed and share the work and
storage limits.

## Integer bitwise complement

Direct `bits.not` maps the saved operand within its declared signed or
unsigned width. Finite sets stay exact and interval endpoints reverse. The
result has a fresh origin and follows the ordinary completion edge. Aliases and
receiver calls retain saved results after source writes. Operation and result
observations qualify independently. Missing histories leave values unavailable,
and known proof control propagates within the existing work and storage limits.

Projected `bits.not` reads the saved step-zero primary of an inline emission
or eligible immutable record. The same transfer uses that domain across source
writes. Projection, operation and normal completion qualify independently,
and missing histories keep the value unavailable.

## Binary bit operations

Direct `bits.and`, `bits.or` and `bits.xor` use the saved signed or unsigned
operands in evaluation order. Finite pairs produce a canonical exact set or
its hull. An interval operand yields the full declared result domain. An
ordinary completion preserves storage and gives the result a fresh origin.
Partial histories leave values unavailable, and known proof control propagates.
Observation and result publication respect the existing work and storage limits.

Projected operands use the primary saved at their own projection stage. The
left projection supplies the value before right evaluation. The right
projection supplies the value before the operation. Inline emissions and
eligible immutable records retain the saved integer across source writes.

## Direct checked integer addition

Direct integer `+` uses the two saved operands at the checked result edge.
Finite inputs contribute exact representable sums. Interval inputs contribute
the sum hull clipped to the declared width. A live result gets a fresh origin.
Independent all-overflow inputs give the normal successor a bottom state and
preserve the operation history. Missing or proof-dependent overflow evidence
leaves the result unavailable.

## Direct checked integer subtraction

Direct integer `-` uses the saved operands in order. Finite operands contribute
all representable differences, and interval operands use a clipped difference
hull. A live result gets a fresh origin. Independent all-overflow inputs keep
the operation state and make the normal successor bottom. Missing or
proof-dependent overflow evidence leaves the result unavailable.

## Direct checked integer multiplication

Direct integer `*` uses both saved operands at the checked result edge. Finite
inputs retain representable products. Interval inputs use the hull of the four
endpoint products clipped to the declared width, including `uint64` products
above `i128::MAX`. A live result gets a fresh origin. Independent all-overflow
inputs keep the operation state and make the normal successor bottom. Missing
or proof-dependent overflow evidence leaves the result unavailable.

## Direct checked integer division

Direct integer `/` uses both saved operands at the checked result edge.
Finite pairs contribute representable quotients truncated toward zero. Pairs
with a zero divisor or signed minimum divided by `-1` are discarded. An
interval operand yields the full declared result domain. A live result gets
a fresh origin. Independent finite inputs with no quotient keep the operation
state and make the normal successor bottom. Missing history or proof-dependent
failure evidence leaves the result unavailable.

## Direct checked integer remainder

Direct integer `%` uses both saved operands at the checked result edge. Finite
pairs with a nonzero divisor produce remainders. Nonzero results retain the
dividend's sign, and signed minimum `% -1` yields zero. An interval operand
yields the full declared result domain. A live result gets a fresh origin.
Independent finite inputs with only zero divisors keep the operation state
and make the normal successor bottom. Missing history or proof-dependent
failure evidence leaves the result unavailable.

## Projected checked integer addition

Projected integer `+` uses the primary saved at each operand's projection
stage. Inline blocks and eligible immutable records supply the primary in
either position. Finite pairs contribute representable sums and interval
inputs give a clipped sum hull. Independent all-overflow inputs leave the
projection and operation states intact and make the normal successor bottom.
Missing or proof-dependent overflow evidence leaves the result unavailable.

## Projected checked integer subtraction

Projected integer `-` subtracts the saved right value from the saved left
value. Each projected operand uses the primary saved from its inline block or
eligible immutable record. Finite pairs retain representable differences and
interval inputs give a clipped difference hull. Independent all-overflow
inputs keep projection and operation histories and make the normal successor
bottom. Missing or proof-dependent overflow evidence leaves the result
unavailable.

## Projected checked integer multiplication

Projected integer `*` uses the primary saved at each operand's projection
stage. Finite pairs retain representable products. Interval inputs use the
hull of the four endpoint products clipped to the declared width, including
`uint64` products above `i128::MAX`. Independent all-overflow inputs keep
projection and operation histories and make the normal successor bottom.
Missing or proof-dependent overflow evidence leaves the result unavailable.

## Projected checked integer division

Projected integer `/` uses saved primaries in operand order. Finite pairs keep
representable quotients truncated toward zero and discard pairs with a zero
divisor or a signed minimum divided by `-1`. An interval operand yields the
full declared result domain. Independent finite inputs with no quotient keep
projection and operation histories and make the normal successor bottom.
Missing or proof-dependent failure evidence leaves the result unavailable.

## Projected checked integer remainder

Projected integer `%` uses saved primaries in operand order. Finite pairs
with a nonzero divisor yield remainders. Nonzero results retain the dividend's
sign, and signed minimum `% -1` yields zero. An interval operand gives the full
declared result domain. Independent finite inputs with only zero divisors make
the normal successor bottom and retain the projection and operation histories.
Missing or proof-dependent failure evidence leaves the result unavailable.

## Inline right primary literal widths

An untyped left numeric literal takes a known width from a directly emitted
primary in an anonymous inline right block. The hint resolves lexical
declarations before operand checking in source order. Bound
numeric names and explicitly typed operands keep their widths.

## Conditional inline primary literal widths

The width hint collects agreeing numeric types through matcher arms in the
same anonymous inline right block. Unknown or conflicting widths use the
ordinary operand context. Source conformance covers both `int8` branches,
execution after emission, E204 for an incomplete primary and E207 for
conflicting widths.

## Labeled inline primary literal widths

Bare and self-targeted emissions in a labeled inline right block supply the
left literal width, including agreeing matcher arms. Other primary targets
supply no width. Ordinary checking resolves labels and verifies completion.
Source cases cover distinct outer and inner targets, E204 on early completion
and E205 for a duplicate. A nested block emitting to a parent still lacks a
width hint when the parent has no direct primary.

## Bit operations in list capacities

The extent form check recognizes resolved bit functions and checks receivers
and arguments against the ordinary input rules. Source cases cover aliases,
receiver calls, checked overflow and negative capacities. Direct block and
user function operands remain outside ordinary extent evaluation.

## Integer shifts

The [shift functions](../docs/reference/stdlib/text-and-data.md#numeric-conversions-and-shifts)
preserve value width and check the full `usize` count before truncation.
Required evaluation, initializer histories and inline hints keep the count
independent of the shifted value. Effect reports retain a checked edge.
Shift result domains for proof analysis remain open.

Source cases cover values, computed capacities, E108 and P007. Native tests
cover operand order, skipped effects, mapped sites and cleanup propagation.

## Type constructors

[Parameterized type constructors](docs/COMPUTED_TYPES.md#parameterized-type-constructors)
validate a single primary at definition and bind type and integer arguments
in source order under the caller's required root. Results retain lexical
type aliases and support nested lists, unions, subtraction and comparisons.
No runtime functions or calls are emitted. Source cases cover E211 for a
runtime capacity and E212 for wrong arity or integer width. The depth limit
has seeded internal coverage.

Zero-argument helpers support the same constructor forms. Direct debug
calls in helper statements and emissions report E219 without producing
output, including resolved aliases after an emission. General helper purity
and exports remain open.

## Type helper control

Nested scopes in type helpers resolve labels and immutable control aliases
lexically. Only reached statements and expressions consume evaluation
steps. A skipped restart does no work. Direct and aliased unconditional
restarts exhaust the calling root with E220. Mutable scratch and conditional
jumps remain open.

## Generic type aliases

[Structural aliases](docs/COMPUTED_TYPES.md#structural-generic-aliases)
retain ordered binders, symbolic documentation and definition-site types.
Substitution evaluates caller arguments in order and shares the enclosing
type budget. Six required cases cover nested records, nullable arguments,
explicit exports, facade initialization, E203, E207 and E212. Arbitrary
computed bodies remain open.

## Generic functions

Direct templates check parameter moves and structural results at
declaration time. Explicit and inferred calls retain lexical types,
borrow checking, ordered effects and a common type construction budget.
Documentation resolves symbolic parameters before specialization.
Skipped blocks with complex structure and no other evidence, arbitrary
generic bodies and constrained callbacks remain open.
[Supported cases](docs/COMPUTED_TYPES.md#direct-generic-functions)

## Generic capabilities

[Copying and transfer constraints](docs/COMPUTED_TYPES.md#copying-and-transfer-constraints)
resolve through lexical names and aliases. Both direct functions and
aliases check every binder, including erased and nested arguments.
Borrowed field reads check the selected constituent. Lifetime checks
remain active after copying. Partial moves and exclusive parameters
combined with aggregate results remain open. Task execution is separate.

## Callable constraints

[Direct callbacks and scalar captures](docs/COMPUTED_TYPES.md#callbacks-and-scalar-captures)
support closed signatures, immutable pointer aliases, type-only outer
reads, creation-time scalar snapshots and nested calls. The checker
follows effects through recursive groups and rejects erased purity.
Mutable environments, reference or owner captures, dynamic pointer
selection, dependent callback signatures and unknown write origins
remain open.

## Project loading

[Local projects](docs/MODULES.md#local-projects) support nearest-manifest
entry and profile selection, independent CLI overrides, int32 exit
status, E506 and output protection. Alias paths normalize before
canonicalization and cannot enter other packages. Re-exported modules
retain public functions, types, metatypes and runtime fields. The root
facade is checked without starting otherwise unused modules.

Immutable manifest settings share the required budgets. The evaluator
checks build, test, editor and gatostyle policy and recognizes all 35
foundational names. Outer facade captures, unproven calls and general
manifest evaluation remain open. Git HTTPS sources and selectors
normalize before resolution. Missing remote locks report E503.
Selected remote content still stops at B001. Lock schema 1 restricts remote
aliases more narrowly than the language restricts local names.

Native tests cover project discovery, hard links, symlink confinement,
facades, initialization and diagnostics. Four required source cases
exercise re-exported values and types. Checking all 16 worked projects still
hits gaps, including missing library members, task executors and E004
on embedded record types in `composition`.

[Path packages](docs/MODULES.md#path-packages) resolve by canonical
directory in declaration order. Public facades use their own aliases.
A diamond shares initialization. Two separate packages referencing the
same external source each get their own instance. The application
supplies build policy. Dependency locks are ignored. Selected native
artifacts remain gated. The runner uses offline project mode only for
an adjacent manifest declared in the fixture. Thirteen project cases
cover accepted execution and invalid imports and settings.

Exact-byte source and manifest checks now share the protected input
list. The first artifact hashing consumer pins SHA-256 through
`sha2` 0.10.9. Cargo resolved the new dependencies offline without
changing existing versions. The exact descriptor digest, 38 module
tests, 50 native tests and Clippy pass, including changed source and
line-ending detection and retained source after verification.
Schema 1 lock reading uses pinned `serde` and `serde_json`, resolved
offline. All 4,235 library tests, 14 native project tests and Clippy
pass, including duplicate keys, wrong JSON shapes, invalid Unicode,
unknown fields and E503 at mod.lock without writes. Parsed locks
are checked for sorted unique identities, canonical selectors and
digest consistency. Six artifact tests, six native package tests and
Clippy pass, including the schema example and mutated locks. Lock use
still needs distribution and content checks. Relative origins and
aliases match exact canonical selectors. Seven project and six
artifact tests, 15 native tests and Clippy pass. Stale origins and
changed selectors are E503 without lock writes. The version command
reports the compiler selected by Cargo. Ten native CLI tests, Clippy
and documentation links pass. An empty runtime PATH still reports
Rust 1.100.1 and LLVM 23.1.7, matching this build.
The version command recognizes a descriptor beside an installed
`bin/meowy` tree. Nine artifact tests, ten CLI tests and Clippy pass.
A relocated debug compiler reported the independently calculated
descriptor digest. A wrong compiler digest failed with E507. This
checks inventory integrity only. Host glibc 2.44 does not establish
the 2.31 baseline. The unbundled identity covers the compiler,
embedded runtime, driver, linker, host libraries and target link
inputs. All ten artifact and ten native CLI tests and Clippy pass.
The digest matched independent hashing of 37 inputs in two working
directories. Optimizing only `sha2` in development builds reduced
the two local checks from 4.58/4.59 seconds to 0.28/0.27 seconds.
Both new results match independent hashing of the rebuilt executable
and its inputs. These timings are host-specific.
Locked local builds compare the descriptor version and digest and
retain the original lock as a protected input. Eighteen selected
unit tests, 16 native tests and Clippy pass, including E507 before
application checking and hard-link protection. A host link probe
ran with only declared inputs but requires GLIBC_2.34. Snapshot
and inventory reads share a streaming SHA-256 implementation.
Eleven artifact, one snapshot and 11 native tests and Clippy pass,
including exact byte limits and short files. The existing host
command moved to `driver/link.rs` with the same flags and tool
paths. All 31 selected native tests and Clippy pass.
The installed driver verifies the descriptor and selects explicit
CRT objects, libraries, runtime and LLD. Eleven artifact and twelve
native CLI, lock and relocation tests and Clippy pass. A moved
compiler ran both profiles with empty PATH. Missing descriptors or
changed payloads report E507. The ELF outputs required GLIBC_2.34.
The full tool library closure and the minimum host still need tests.
The Rust `xtask` stages host bootstrap inputs in a digest-named
directory. Two staging tests and Clippy pass. Reassembly matched all
32 members and the descriptor. An independent schema and SHA-256
check passed after relocation. The moved debug bundle ran the locked
geometry fixture in both profiles with empty PATH. Only libc, libm
and the system loader resolved externally.
The target stage selects 1,511 GNU and Linux headers separately from
334 Clang resource headers on this builder. The standalone C11 probe
uses only these include roots. All three xtask tests, Clippy, schema
validation, reassembly, 1,885 exact inventory digests and both
relocated application profiles pass. The host sysroot remains a
bootstrap input only. Four xtask tests, Clippy and an independent
schema and hash check pass for 1,966 debug bundle members. The
metadata records 24 Cargo and 18 native packages without local paths.
Seven schemas and 68 notice files are present. Both profiles execute
after relocation. The release compiler references GLIBC_2.39.

Two clean offline `make bundle` builds in separate source directories
produced identical descriptors and 1,966 identical payload digests
and file modes. Remapping removed home and checkout paths from the
compiler, runtime and bootstrap metadata. The isolated source copy
needs the embedded diagnostic reference in addition to the compiler,
runtime, schemas, license and Makefile.
The independent `make check-bundle` gate and 45 Python tooling tests
pass. The gate verifies schema, paths, exact bytes and library lookup.
A fresh relocated copy ran a locked project in debug and release.
Tampering with one startup object prevented execution with E507.
The verifier now streams file hashes without Python 3.11 helpers.
The four verifier tests, Python 3.10 grammar check and full bundle
check pass. Python 3.10 itself is unavailable on this host.
Lock and bootstrap evidence is mapped to the package, target and
artifact contracts. The 37-record inventory, 652 catalog definitions
and 4,725 local links validate.

## Next steps

1. Record the supported assembly workflow and limits. Map the native
   evidence and run repository and bundle checks.
2. Implement the documented Git tree digest with isolated bare
   repositories, checking exact regular-file modes, UTF-8, raw
   blobs, gitlinks and symlinks.
3. Verify the selected distribution and exact local Git object store.
   Check the whole tree, reject escaping paths and resolve transitive
   requests under the root lock before loading application code.
4. Exercise dependency resolution, updates and offline builds using
   isolated repositories. Test conflicting selectors, missing content,
   immutable revisions, atomic writes and distinct package identities.
   Refresh evidence and run the repository gate.

## Validation

The path package gate passed all 14 groups on LLVM/Clang/LLD/ar 23.1.7 and Rust 1.100.1.
It passed 4,231 library tests, 969 native tests and 89 Python tests. The
catalog validates 652 fixtures and 37 reference records. In debug and release,
640 required cases passed with 12 pinned gaps and zero failures. The integer
guard proof queries are blocked by their pinned B001.

Nullable integer equality, non-null integer ordering, scalar guard refinement,
unary scalar analysis, binary bitwise analysis, direct and projected checked
integer arithmetic, inline primary width inference, bit calls in list
capacities, integer shifts, type constructors, direct helper effect
diagnostics, helper control scopes, structural aliases, direct generic
functions, structural capabilities, callbacks, scalar snapshots and
local projects and path dependencies await human review.
[Project verification](../STATUS.md#verification)

## Numeric shadowing implementation

A bound numeric root selects a member. An unbound root permits decimal fallback.
The [numeric guide](docs/NUMBERS.md) covers digit-leading names and the literal
escape. Both compiler profiles and editor suites cover this behavior.

## Still outside this compiler

- Transitive proof dependencies, per-query E225 checks, restart backedges,
  termination dependence, alias and composition histories, remaining direct and
  projected binary arithmetic transfers and callee summaries remain open.
  Descriptor construction and type inspection must charge retained logical
  budgets before proof outcomes and flags can be enabled.
- General required evaluation, generic specialization, mixed union subtraction,
  first-class metatypes, package and lock resolution, public FFI and broader
  ownership and deferred cleanup remain open.
- Full library, public artifact/replay and LSP support, minimum-platform and
  distribution qualification, and human release acceptance remain open.

[Project handoff](../STATUS.md) · [Compiler plan](../COMPILER.md) ·
[Proof contract](../docs/reference/stdlib/proof.md)
