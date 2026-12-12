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

The first scope is local projects with explicit or manifest-selected
entries, directory aliases and path dependencies. Use the existing
parser, required budgets, source spans, canonical imports and safe
output replacement. Check-only commands must never run initialization.
Remote selection, lock verification and deployment policy remain
separate requirements of the same roadmap milestone.
The CLI checks the entry primary for E506 and preserves int32 status
on normal completion, including the final module binding. Both
profiles preserve source spans, module order and panic behavior.
The last full Rust run passed 4,203 library and 948 native tests.
The 635-case standalone catalog passed with 623 required, twelve
pinned B001 gaps and no failures per profile. Project commands need
separate native coverage.

The driver and loader share bounded UTF-8 reads and nearest manifest
discovery. Immutable configuration records, lists and scalars use
lexical lookup and charge copies to the shared required budgets.
Facades are deferred. Fourteen manifest tests and Clippy pass with
build, test, editor and gatostyle settings, including nested selectors,
overrides and the guide sample. Both profiles report unknown fields
and aliased debug I/O at the manifest with no application output.
Manifest snapshots retain the original source. Two filesystem tests
cover nested projects and symlink escapes in selected tool paths.
Selector identity needs the graph. General evaluation remains open.

Local projects support entry selection, CLI overrides, output under
the root and manifest input protection. The original manifest case
checks and runs in both profiles. All 44 selected native tests and
Clippy pass. Of 16 tracked projects, four reach unsupported executor
or alias settings. The others reach library and language gaps,
including E004 on the embedded record type in `composition`.
No worked project is qualified by these checks.
Seven native project, 21 file-module and 37 module tests and Clippy
pass. They cover hard links, invalid child projects, target overrides,
E506 for project entry imports and E502 for standalone cycles.
All 16 manifest and 15 foundation tests and Clippy pass, including
E508 for all 35 documented modules in both import tables. Numeric
local aliases work at the schema layer. Lock schema 1 restricts
serialized remote aliases to a narrower spelling. All 19 manifest
tests and Clippy pass with Git HTTPS source normalization, full SHA-1
commit IDs, tag and branch selectors without transport access.
Normalized imports survive evaluation. All eight native project tests,
19 manifest tests, two filesystem tests and Clippy pass. Both profiles
reject missing remote selections with E503 before application checking
without writing a lock. Existing locks still stop at B001.
Aliases normalize exact .mwy paths, check symlink confinement and
reject foreign packages. External sources share the declaring context.
All 37 module tests, 45 native tests matching `project`, 21 file
tests and Clippy pass. Three alias tests cover diagnostics, identity
and order. Named immutable re-exports retain the source module's
callable identities and their existing runtime data slots. Unit
checks for modules, exports and numeric lookup, 23 native file tests,
six imported input tests, three alias tests and Clippy pass. Nested
calls, privacy and typed numeric field copies run in both profiles.
Four new required value and type namespace cases pass in debug and
release. The 639-case inventory, coverage report and links validate.
Qualified ordinary, generic and metatype names follow public
module values. All 22 export, 11 metatype, nine native exported
type, seven documented module and 23 file-module tests and Clippy
pass, including nested documentation links and missing type errors.
The root facade graph is checked separately from startup. All 37
module, 20 manifest, 13 native project and alias, 23 file-module tests
and Clippy pass. Unused module initialization stays silent. Shared
sources initialize once. Original manifest spans, hard links, nested
type checks and E506 are covered. Outer manifest captures and unproven
calls remain gated. The coverage inventory maps the project tests
separately from the standalone catalog. All 37 reference records,
639 fixture definitions and 4,649 local links validate.

## Next steps

1. Expand local package declarations in `project` by canonical
   directory. Test dependency locks, missing declarations, diamonds,
   cycles and budgets before loading source.
2. Pass package context through the module loader. Resolve each bare
   package through its own facade, reject declared entry imports and
   share module instances only within one package.
3. Exercise local package policy, source order, external aliases,
   transitive requirements and input protection in both CLI profiles.
4. Test CLI workflows in both profiles, document the supported scope,
   refresh coverage and run the repository gate.

## Validation

The callback gate passed all 14 groups on LLVM/Clang/LLD/ar 23.1.7 and Rust 1.100.1.
It passed 4,203 library tests, 945 native tests and 86 Python tests. The
catalog validates 633 fixtures and 37 reference records. In debug and release,
621 required cases passed with 12 pinned gaps and zero failures. The integer
guard proof queries are blocked by their pinned B001.

Nullable integer equality, non-null integer ordering, scalar guard refinement,
unary scalar analysis, binary bitwise analysis, direct and projected checked
integer arithmetic, inline primary width inference, bit calls in list
capacities, integer shifts, type constructors, direct helper effect
diagnostics, helper control scopes, structural aliases, direct generic
functions, structural capabilities, callbacks and scalar snapshots await
human review.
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
  first-class metatypes, package/manifest resolution, public FFI and broader
  ownership and deferred cleanup remain open.
- Full library, public artifact/replay and LSP support, minimum-platform and
  distribution qualification, and human release acceptance remain open.

[Project handoff](../STATUS.md) · [Compiler plan](../COMPILER.md) ·
[Proof contract](../docs/reference/stdlib/proof.md)
