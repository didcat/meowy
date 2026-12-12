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

Implement [the bit shift contract](../docs/reference/stdlib/text-and-data.md#numeric-conversions-and-shifts)
for signed and unsigned operands. Preserve the value width, use a separate
`usize` count, discard high bits on left shift and sign-extend signed right
shifts. A known excessive count reports E108. A dynamic one must report P007
with the width, original count and source site in both profiles.

The backend checks the full count before truncation and captures P007 through
the existing panic outcome. Five backend scalar tests and two runtime site
tests pass, including all widths, counts of 256 and `usize` maximum and
escaped source names in debug and release. Formatting and Clippy pass.
Internal shift plans separate value and count types. Scalar tests cover
constant folding for all widths, projected values and counts, and E108
for an invalid constant count even when the value is dynamic.
Graph capture and effect reports require the correct count and result types
and a checked completion edge. The shift, binary stage and binary effect
tests and Clippy pass. All ten bit tests pass after source registration.
Native probes in both profiles confirm signed and unsigned results, operand
order and P007 for count 256. Required scalar evaluation and retained
initializer inputs now include shifts. Twelve bit and 13 initializer tests
pass, including original E108 sites, eligibility, proof marks and exact work.
Required block operands and comparisons now use independent count hints.
All 196 computed type tests, six shift call tests and Clippy pass. A skipped
shift guard charges only the short-circuit operator and the left boolean.
The inline hint retains lexical bit function identities and ignores the
count when choosing a width. All 12 scalar record tests, 14 bit tests and
Clippy pass, including local aliases and shadowed names. Native source
probes pass for shift results, E108, P007 and computed capacities in both
profiles. Projected effect reports, mapped P007, cleanup propagation and
all four native bit tests pass, including the exact stopped-call P006 span.

## Next steps

1. Add required source cases for values, computed capacities, E108 and P007.
   Regenerate coverage and run the cases in both profiles.
2. Update the compiler documentation and run the complete gate.

## Validation

The list capacity gate passed all 14 groups on LLVM/Clang/LLD/ar 23.1.7 and Rust 1.100.1.
It passed 4,098 library tests, 925 native tests and 86 Python tests. The
catalog validates 583 fixtures and 37 reference records. In debug and release,
563 required cases passed with 20 pinned gaps and zero failures. The integer
guard proof queries are blocked by their pinned B001.

Nullable integer equality, non-null integer ordering, scalar guard refinement,
unary scalar analysis, binary bitwise analysis, direct and projected checked
integer arithmetic, inline primary width inference and bit calls in list
capacities await human review.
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
