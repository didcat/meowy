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

Qualification requires products from both saved operands, exact representable
finite products, clipped signed and unsigned interval hulls, and safe handling
of `uint64` products above `i128::MAX`. The normal successor must be bottom for
independent all-overflow inputs and conservative for missing or proof-dependent
evidence.

The LLVM 23.1.7 baseline passed all 14 groups before the multiplication changes.
Draft multiplication fixtures match the existing P002 and E107 behavior in
debug and release.

The domain transfer now filters finite products and clips four-corner interval
hulls. Products beyond the host intermediate saturate outside every supported
target width before clipping. All eight arithmetic domain tests and formatting
passed.

Direct `*` uses the shared checked snapshot path. All 646 scalar fact tests,
formatting and Clippy passed. The tests cover saved operands, guard-refined hulls,
checked completion, partial and proof-dependent inputs, and atomic budget
reservation. Existing missing-history fixtures explicitly omit observations.

## Next steps

1. Add required P002 and E107 fixtures, regenerate conformance coverage, and
   commit after both profiles agree. Run `make test`, then update the handoffs
   and roadmap with actual results.

## Validation

All 635 scalar fact tests, formatting and Clippy passed. Subtraction tests cover
saved operand order, clipped hulls, checked completion, missing and dependent
histories and atomic publication. The required subtraction cases matched
stdout, runtime P002 and static E107 in debug and release.

The baseline gate passed all 14 groups on LLVM/Clang/LLD/ar 23.1.7 and Rust 1.100.1.
It passed 4,028 library tests and 925 native tests. The catalog validates 558
fixtures and 37 reference records. In debug and release, 537 required cases
passed with 21 pinned gaps and zero failures. The integer guard proof queries
are blocked by their pinned B001.

Nullable integer equality, non-null integer ordering, scalar guard refinement,
unary scalar analysis, binary bitwise analysis and direct checked addition and
subtraction await human review.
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
