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

Each export carries the immutable bindings preceding it. A private
scope exposes them to exported values, functions and type extents.
Nested field and one-based list reads preserve lexical names. Whole
record and list copies keep fixed scalar types and private fields.
Materialization tests cover exact slot and UTF-8 limits. Excessive
nesting and invalid positions stop dependency lock replacement.

Immutable manifest settings share the required budgets. The evaluator
checks build, test, editor and gatostyle policy and recognizes all 35
foundational names. Git HTTPS sources and selectors normalize before
resolution. Missing remote locks report E503. Lock schema 1 restricts
remote aliases more narrowly than local names.

[Manifest values](docs/MODULES.md#manifest-values-in-exports) include
typed scalar operations, one-based indexing and usize lengths. The
checker resolves size calls before inferring adjacent literal widths.
Skipped operands still undergo name, type and effect checks. The
facade checker resolves imported members and rejects transitive
effects with E505 without running initializers.

Five required projects exercise lexical scope, privacy, arithmetic,
checked integer overflow and transitive effect rejection. The bundled
compiler passed all five in both profiles. The documentation example
printed 5, 8 and 4. Binary expressions avoid retaining the larger
operand handler on every recursive step. The default-stack suite
includes the 64-term list probe and exact overflow location.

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

Exact-byte source, manifest and lock snapshots share the protected
input list. Schema 1 locks reject duplicate keys and invalid encoding,
record shapes, package IDs, ordering, selectors, digests and local
origins. Each request uses the declaring package's canonical ID and
alias. The running distribution version and digest must match.
Ordinary builds retain the original lock without writing it.

[Offline dependencies](docs/MODULES.md#offline-dependencies) use
isolated Git object reads without lazy transport or replacement
objects. The reader verifies each Git ID with SHA-1 and the sorted
whole-tree digest with SHA-256, including unused files and dependency
locks. Verified snapshots retain package IDs and member paths in
diagnostics. Git imports, aliases, entries, native paths and local
subpackages must stay inside the selected repository.

`deps resolve` retains pins, fills missing requests from cached
commits, branches or tags, and prunes unused records. Named updates
retain shared requests. Only a full update adopts a new distribution.
Commands validate all facades without executing initializers or
requiring an entry. Writers coordinate on the project directory and
recheck source snapshots and prior lock bytes before replacement.

The native suite and bundle checker exercise Git stores and locks
outside the source catalog's staging format. CLI tests rejected
substituted objects on first resolution with E504, accepted packed
objects, preserved existing locks on failure and kept a no-op's inode.
A named update produced `2, 1, 1` across the exclusive and shared
requests. A full update produced `2, 2, 2`.

## Bootstrap distribution

[Offline assembly](../tools/README.md#offline-bootstrap-bundle) uses a
Rust xtask and remapped build paths. Clean builds in two source trees
matched all 1,975 inventory entries, file modes and descriptor bytes.
`make check-bundle` passed schema, payload and library checks. With
empty PATH after relocation, the bundled tools generated the expected
lock, handled named and full updates, preserved pins without branch
metadata and ran local and Git packages in both profiles. Missing
branch metadata blocked an update with E501. Changing a startup
object blocked execution with E507. The four verifier tests passed.
The development identity includes the executable, embedded runtime,
host tools, shared libraries and target link inputs. The CLI reports
the real compiler versions. The verifier passed a Python 3.10 grammar
check but that interpreter is unavailable on this host.

The installed driver uses explicit LLD, CRT, runtime and library paths.
Only libc, libm and the system loader resolved externally for the
tools. The host uses glibc 2.44. The compiler references GLIBC_2.39.
Debug and release application probes printed 73 with empty PATH,
linked only libc and required GLIBC_2.34. A complete library,
pinned rule data, offline builder inputs and minimum-host qualification
remain open.

## Manifest helpers

The next package requirement is [pure configuration helpers](../docs/reference/modules-and-ffi.md#the-project-manifest).
Check signatures, lexical inputs, callee effects and body types before
evaluation. Execute checked expressions under the enclosing manifest
budget. No initializer or host operation may run. An invalid call must
preserve the root lock. Direct and nested scalar calls now use
explicit frames in `manifest/execute.rs`. The 32 manifest and 13
native tests passed with Clippy and a debug build. Both profiles
used helper results for entry selection, dependency paths and list
extents. Exact step, call and slot counts, checked failures after
emission, argument order and E220 on unbounded recursion are covered.
Matcher branches, nested blocks and named transfers now use a
per-call range of block targets. Leave retains the emitted value.
Restart discards partial results and resumes with outer scratch
intact. A recursive sum returned 32,640 at 256 active calls.
The next call failed with E220. Infinite restart reached the
one-million-step limit. The 32 manifest and 17 native tests,
Clippy and a debug build passed. Both profiles covered nested
argument unwinding and failed resolution preserved lock absence.
Named outputs and projected fields now use checked block targets.
Mutable scratch is tracked through containers and rejected at
the configuration boundary. All 33 manifest tests, 15 native
tests, Clippy and a debug build passed. Both profiles used a
helper-built build section, composed fields and reset a restarted
output. Named emissions charge one slot without synthetic steps.
List results now retain the checked element type and capacity.
Arguments and elements are scheduled one at a time and each
initialized list slot is charged separately. CLI probes preserved
empty and partial capacities through records and nested lists. All
34 manifest and 34 native tests, Clippy and a debug build passed.
Nested checked children count toward the 65,536-slot export limit.
Size and one-based index checks are shared across helpers and
configuration. All 35 manifest and 35 native tests, Clippy and a
debug build passed. Append preserves the receiver snapshot and
reports argument failures before fullness. Indexing charges text
copies only when materialized. Direct calls in facades and typed
record inputs remain gated. List parameters and annotations now
use the expected element type on fresh literals and retain the
capacity of existing values. Probes covered fresh empty lists,
nested literals, fixed numeric names and E212, E216 and E103.
All 36 manifest and 28 native tests, Clippy and a debug build
passed. An eight-slot list of two strings charged two elements
and six UTF-8 bytes per materialization. Ordinary function probes
confirm E204 for missing record fields, E212 for extra fields or
wrong types and E216 for literal overflow. Input shape checking
and typed annotations in `manifest/inputs.rs` passed all 36
manifest and 18 focused native tests, Clippy and a debug build.
Record literals now receive each expected field type by name.
Bound records retain their shape. Probes for reordered fields and
nested lists ran. All five invalid shapes matched ordinary calls.
All 36 manifest and 27 native tests, Clippy and a debug build
passed, including nested lists in records, records in lists and
argument diagnostics at the original byte offsets.
Facade calls now record evaluated results at exact local byte
ranges. The module checker applies them to its own AST copy after
import discovery. Probe results cover nested calls, returned
records and lists and exact diagnostic spans. The 45 targeted
unit and 28 native tests, Clippy and a debug build passed. Identical
call offsets in two packages retained distinct results. The source
AST kept the call while the compiled program had no helper function.
Scalar annotations inside exports now use lexical aliases and the
prelude type environment before a helper reads an argument. Direct
and aliased scalar probes preserved local widths, including a
shadowed uint8. A computed argument got E212 because all facade
operators were deferred. Evaluate known scalar operands with the
resolved context and defer unresolved module inputs. All 44
native tests passed with Clippy and a debug build, including
type aliases before and after shadowing, E216, E107 and E212.
Runtime helper references remain open.
Manifest helper declarations reuse the ordinary signature and
body checker with immutable lexical inputs. Aliases retain the
checked function ID. Type construction and required effects share
the manifest root. The facade checker isolates application functions.
All 34 selected unit and 20 native tests, Clippy and a debug build
passed, including unused invalid helpers and unchanged lock bytes.

## Next steps

1. Retain private helper declarations when application code or
   skipped operands still reference them. Rebind function IDs in
   source order and verify private scope and runtime execution.
2. Check helper outcomes and unchanged locks through the CLI and
   required source fixtures in both profiles.
3. Document supported helpers and gaps and rerun both gates.
4. Add HTTPS retrieval to the verified store. Confirm that locked
   builds never advance a revision and offline commands never fetch.

## Validation

`make check-bundle` and all 14 groups of
`make test LOG_DIR=build/verification-manifest-inputs` passed on
LLVM/Clang/LLD/ar 23.1.7 and Rust 1.100.1. The gate passed 4,267
library tests, four xtask tests, 1,002 native tests and 93 Python tests.
The catalog validates 657 fixtures and 37 reference records. In debug
and release, 645 required cases passed with zero failures. All 12
unsupported cases matched their pinned B001 messages, including both
integer guard proof queries.

Nullable integer equality, non-null integer ordering, scalar guard refinement,
unary scalar analysis, binary bitwise analysis, direct and projected checked
integer arithmetic, inline primary width inference, bit calls in list
capacities, integer shifts, type constructors, direct helper effect
diagnostics, helper control scopes, structural aliases, direct generic
functions, structural capabilities, callbacks, scalar snapshots and
manifest values, local projects, path and Git dependencies, lock updates and bootstrap
assembly await human review.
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
- General required evaluation and specialization, mixed union subtraction,
  first-class metatypes, pure manifest helpers, online package retrieval,
  public FFI, broader ownership and deferred cleanup remain open.
- Full library, public artifact/replay and LSP support, minimum-platform and
  distribution qualification, and human release acceptance remain open.

[Project handoff](../STATUS.md) · [Compiler plan](../COMPILER.md) ·
[Proof contract](../docs/reference/stdlib/proof.md)
