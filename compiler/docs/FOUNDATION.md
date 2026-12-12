# Foundation values and ownership gates

The bootstrap resolves `@"core"`, `@"debug"`, `@"memory"`, `@"strings"`, `@"bits"`,
`@"tasks"` and `@"proof"` through ordinary lexical lookup. Local names do
not create intrinsics. Module, item and type aliases preserve the
resolved identity. The tasks module supplies
[transfer constraints](COMPUTED_TYPES.md#copying-and-transfer-constraints).
Unimplemented members of the partial memory, strings, proof, bits and
tasks modules remain B001.

The [`core.literal` intrinsic](NUMBERS.md) consumes numeric syntax through its
resolved identity, including immutable aliases. Its operand bypasses numeric
name and numeric-root member lookup while retaining ordinary literal typing and
range checks. `@"core".literal(10.4)` constructs a decimal even when `10` is bound.
The result is ordinary scalar HIR; no runtime callable or library allocation is
introduced.

## Proof revision metadata

`proof.revision` is the static `uint32` constant `1`. Module/member aliases preserve
its identity and width; importing the package has no initialization effects.
Immutable unannotated aliases need no runtime storage. Scalar uses and explicitly
annotated or mutable bindings can materialize the value normally.

```meowy
proof : @"proof"
debug : @"debug"
revision : proof.revision

<Items> : {
    count : proof.revision
    -> <uint8[count]>
}

items <Items> : [7]
debug.print(revision)
debug.print(items[1])
```

This prints `1` and `7`. Within required blocks, direct member reads and aliases
support ordinary integer arithmetic, comparisons and type queries with checked
widths and existing bootstrap budgets. The fixed revision is not a proof answer
and may determine a type extent. General extents outside an active required block
retain their existing syntax restrictions.

The [proof reference](../../docs/reference/stdlib/proof.md) defines a larger contract.
Queries, result construction, flag inspection and assertions remain B001; this
metadata slice does not implement or qualify executable proof analysis.

## Proof descriptor type aliases

The type namespace recognizes `proof.Always`, `proof.Never`,
`proof.Indeterminable`, `proof.Result` and `proof.Flags` as opaque static identities.
Local aliases and explicit file-module type exports preserve these identities and
privacy. They add no runtime storage and retain their names in generated API pages.

```meowy
proof : @"proof"
<Outcome> : <proof.Result>
<Guaranteed> : <proof.Always>
<Again> : <Outcome>
```

These declarations name types; they construct no proof result. An attempted
runtime binding, record field, list element or reference using a descriptor type
reports E223. No same-shaped record can provide a runtime descriptor value.

`proof.Result` names the reference's closed result union, but the bootstrap cannot
yet construct descriptor unions with adjacent type suffixes. Those constructors,
first-class descriptor type values, descriptor function signatures and `Bounds<T>`
remain B001. Active alternatives, retained observation origins and descriptor
inspection still require the later metadata evaluator.

## Deferred proof query checking

The checker recognizes type-only `proof.can_copy<T>()` through ordinary module and
member aliases. It retains the checked type argument, call origin, owner, target
and revision as pending metadata. No Always/Never/Indeterminable answer is formed.
Every program containing a pending query still fails with B001 before code generation.

Immutable local bindings can copy pending metadata without runtime storage or
creating another query. An explicit `proof.Result` annotation and a direct type
alias such as `<Result> : result<>` retain the fixed declared result type.
Annotations claiming a narrower alternative fail E207. Runtime storage, formatting,
truthiness, mutable bindings, captures and runtime-typed exports fail E223.
Static descriptor metadata exports remain B001 until their implementation exists.

Type queries on a pending binding's `always`, `never` and `indeterminable` fields
resolve to `boolean` without evaluating the answer. For example,
`<Flag> : result.always<>` declares an ordinary boolean type alias; that type may
also be used as another query's type argument. Copies and grouped bindings keep
these signatures. The type query charges dispatch and type materialization,
without replaying the original observation. Direct flag values and queries on
inline observation calls remain unavailable. Every pending observation still
reaches the B001 evaluation gate after ordinary checks; this does not enable
proof-derived scalar values or complete transitive dependency tracking.

Initializer evidence carries an internal dependency mark through evaluated scalar
operations, selected block conditions and record copies/projections. Required type
construction rejects marked reads with E225 while fixed type queries remain
answer-independent. Seeded checker tests validate this boundary; source programs
cannot produce marked flag values yet. A structural HIR walk additionally retains dependencies in skipped operands,
block successors, call arguments and indices. Ordinary binding copies preserve
these marks even when selected initializer evaluation skips the marked source.
Marked expressions do not supply scalar constants or correlated boolean guards
to base checking. Both branch successors remain possible, so marked conditions
cannot hide loan conflicts. Ordinary constants and guard correlations are unchanged.
Matcher bodies carry lexical proof-control marks into ordinary bindings and their
initializer evidence, including nested ordinary conditions. Enclosing control and
lexical scopes restore after success or error. Pending observation calls retain
those control marks and report E225 after ordinary type/ownership validation,
even if an earlier independent query still awaits evaluation. Descriptor copies
create no observations; fixed flag type queries remain permitted. Later independent
statements do not inherit a completed matcher body's control mark unless a derived
leave changes their availability. Forward leave continuations mark subsequent
statements and matcher arms until the target scope joins, including intervening
scopes, writes and pending query availability. Errors restore enclosing control;
independent statements after that join remain unmarked. Expression evaluation
boundaries also refresh continuation control, so later call operands and indexed
assignment operands mark temporary availability correctly. Final coercion errors
restore enclosing control, and operand-local joins do not taint later independent
temporaries. Validated restart sites retain bounded target, function-owner, source
span and proof-control evidence under their existing RestartId, separately from
forward continuation flags. Pending queries retain bounded active block identities
from their own function and link to restart targets in either registration order.
Descriptor copies keep the original query scope; recognition alone records nothing.
These associations do not change query control flags or evaluate outcomes. Backedge
propagation and termination dependence remain unimplemented.
Direct local assignments and owned field/list-element writes retain dependencies
from the RHS, evaluated indices and lexical control. These marks conservatively
cover the whole destination owner and survive later independent overwrites.
Failed type/mutability checks do not mark a destination. Emitted-slot aliases share
marks through their canonical storage root. Ordinary scalar-reference bindings retain
bounded owner sets through copies/reborrows and observe later owner marks. Mutable
retargeting conservatively merges old/new owners; earlier copies retain their
origin snapshots. Sets have at most 256 owners and use the analysis work budget.
Unknown origins preserve known possibilities and explicitly remain incomplete.
Indirect stores with marked RHS, target or lexical control mark all retained
owners after ordinary checks, or report B001 if origins are incomplete. This does
not replace borrow/loan validation.
Indirect-store graph operations separately retain exact target/RHS roots and a
bounded owner snapshot captured before RHS checking. Retargeting the reference
cell during the RHS does not change that snapshot. Canonical slot aliases share
owner IDs; reference-cell IDs are not substituted for pointees. Incomplete origins
stay explicit, and owner sets do not identify exact field/element write locations.
The target must complete before address capture and RHS entry; the RHS must
complete before the write effect. These links do not prove reachability or enable
proof evaluation. Existing conservative dependency marks remain separate.
Direct-function calls retain their callee and call-site IDs plus exact argument
roots, with dispatch receivers first. Ordered argument completion leads to an
opaque call-effect stage; a separate return edge permits normal continuation only
when the callee returns. Declared `never` results omit that edge. No purity,
termination or effect summary is inferred. Debug formatting and required/type-only
calls retain separate coverage boundaries.
List literals retain ordered element roots by source position, including scalar
elements checked later for contextual inference. Empty construction is explicit;
nonreturning elements do not publish a list result. Union candidate selection and
coercions remain unchanged. Custom effect-block elements capture exact grouped
roots after form recognition, then connect checked prefix/emission statements and
block results. Candidate probes allocate no roots and effects are checked once.
Failed checks restore the active point, scope/frame depths, owner and reach.
Construction links do not establish complete value provenance or proof outcomes.
Union-context lists also retain the final conversion decision for each exact
element root. Primary extraction and union conversion occur after that source
completes and before the next element or list construction. Earlier contextual
conversions are not repeated. Deferred checking still uses source position for
execution order; candidate probes remain free of graph roots. Direct or projected
`never` stops the sequence without suffix/construction edges, even if coercion
changes the final HIR type. Inputs, sequence links and endpoints are validated
together before publication and share the existing edge budget. Candidate
selection, HIR, ordinary diagnostics and required-evaluation gates are preserved.

List-construction reports now require an explicit checked producer record with
capacity, input count, owner, control and source span. Generic expression sequences
do not identify lists. Reports retain exact input roots in source order and optional
final contextual plans; ordinary per-input coercions keep their own reports.
Projection, conversion, construction and result visits are independent. Earlier
stages can survive a stopped input while later input records remain unobserved.
The retained normal flag describes the checked result type; a projected `never`
can still prevent construction after contextual coercion changes that type.

Validation checks complete roots, owners, parent/block relationships, unique source
slots, selectors, operation registration and exact original sequence/endpoint edges.
Input records and their two stage flags cost three shared payload entries each;
unused capacity adds no copies. The 65,536-input cap and shared work/effect limits
apply before publication. Repeated visits merge flags without another payload copy;
conflicts or exhaustion return no partial collection. These records infer no
element values, allocation effects, ownership authority, reachability or proof
answers. Required evaluation, reads, methods and borrows retain their own boundaries.

List/string `size` operations retain exact receiver roots and distinct length
operations. List `add` snapshots the receiver and its length before checking the
item; capacity-success edges then lead to a new list result. Nonreturning receivers
skip arguments, and nonreturning items have no result edge. Original argument,
capacity and loan checks remain authoritative; the receiver is not mutated by `add`.
List indexing and list methods capture implicit shared-receiver loads during
checking. Receiver completion precedes the load; the load precedes the index/add
snapshot or size operation, with no direct bypass. Owned lists, explicit
dereferences and strings do not gain another load. Stopped receivers have no load,
and stopped index/item expressions have no bounds/capacity-success result. These
stages share the existing edge budget and preserve known/unknown lengths, source
owners, call-return conditions and diagnostics. They do not infer pointee storage,
grant loan authority or establish complete value provenance.
Indexed access retains its normal-result decision separately from position
completion. Uninhabited list elements keep their existing bootstrap rejection;
the separate result boundary is structural metadata, not new list-type support.
Shared element borrows retain parent/index roots and reborrow IDs. Parent metadata
distinguishes checked places, existing views and direct statement-owned temporaries.
Address and length capture precede index evaluation; bounds success precedes the
reference result. These stages retain source storage without copying the list,
granting new loan authority or extending temporary lifetimes.
Exclusive indexed borrows retain canonical storage, checked prefix fields and exact
field/index paths. Every containing list has a reservation and length-capture stage
before its index; only bounds success reaches the next address. Final acquisition
follows the completed path. A nonreturning index has no success edge, and its
borrow has no acquisition/result edge. These bounded metadata share the graph's
edge budget and preserve existing loan validation; they neither grant exclusive
authority nor complete restart propagation or proof evaluation.
Debug output retains exact roots for evaluated parts and distinguishes static text
segments. Each operand completes before its part is streamed; that output must
return before the next part begins. Panic initializes its pending message and
streams its prefix before evaluating message operands. Print newline and outer
panic publication follow full message completion. A nonreturning operand keeps
later checked roots without adding later output or completion edges; panic has no
normal result edge. Conditional output-return edges do not assert that I/O succeeds.
These are bounded ordering facts, not effect summaries or proof outcomes.
Ordinary grouped expressions now connect their entry to the exact checked child
and the child's normal result to the group result. These transparent links reuse
the bounded region ledger; a normal port does not prove that the child returns.
Nested calls and short-circuit branches retain their own effect/exit boundaries.
Grouping remains erased in HIR and adds no logical required-evaluation charges.
Formatting and other specialized group-flattening paths retain their own rules.
Ordinary scalar negation, boolean inversion and `bits.not` retain exact operand
roots, operation stages and scalar types before outer union coercion. Integer
negation reaches its result only through an overflow-success edge; floating
negation and the inversion operations use ordinary completion. A nonreturning
operand has no operation/result edge. Signed integer literals keep their direct
literal path, and required-only unary construction stays outside runtime entry
reports. Contextual typing, primary projection and logical charges stay unchanged.
Unary checking also captures primary extraction performed inside its value helper.
That projection occurs after source completion and before the unary operation,
with no direct bypass. Primaries already extracted by expected-value checking are
not repeated or inferred from an existing inner wrapper. Direct Never retains
entry only; invalid projected primaries keep their original rejection. Signed
literals and source-free required construction retain their separate paths.
Formatting retains each evaluated part's exact root and actual primary-projection
decision together; literal text retains no source point. A captured projection
occurs after its source and before that part's output, without a direct bypass.
Never primaries reach extraction but no output or suffix stage. Recursive string
flattening, once-only effects, reference/formattability checks, panic prefixes and
returned-I/O conditions remain unchanged. Scalar results already produced by
another operation are not projected again.
Explicit dereferences retain exact pointer roots, shared/exclusive mode and
pointer-before-load/result order. A nonreturning pointer has no load stage; a
`never` referent has no normal result. This records availability without copying
aggregate type shapes, identifying pointee storage from a reference cell, or
creating loan authority. HIR typing and existing move/lifetime checks remain
unchanged. Implicit dereferences retain separate source boundaries.
Explicit exclusive scalar reborrows retain exact parent roots, their existing
reborrow sites and exclusive mode. Parent evaluation precedes reborrow and result
availability, with no referent load. Stopped parents allocate no site and have no
operation/result edge. These links preserve existing parent suspension, transfers
and lifetime checks without granting authority. Direct shared `&*p` reborrows also
retain exact parents, existing sites and distinct parent/result modes. Shared and
exclusive parents preserve scalar, aggregate and reference-cell pointees; bounded
comparison work retains no aggregate shape copies. Stopped parents retain the
requested result mode without a parent mode, site or result edge.
Implicit exclusive-to-shared conversion retains a distinct checked raw-expression
root and the existing shared reborrow site. Raw call/borrow results precede
conversion and cannot bypass its result stage. Shared-reference expectations keep
their caller-facing roots; nested groups forward already-shared results without
duplicating sites. Stopped contexts allocate no site and retain entry links only.
These links reuse bounded reborrow validation and the shared edge budget, preserving
existing typing, parent suspension and lifetime checks. Expected primary extraction
and other coercions use the separate stages described below.
Ordinary runtime fields retain exact receiver roots, resolved field indices and
the decision to insert a shared-reference load. Receiver completion precedes that
load, when present, then field selection and result availability. Explicit receiver
dereferences keep their own stages, and call-return conditions are not bypassed.
The selected field and receiver field count are recorded before narrowing, with
bounded type validation and no retained aggregate type copies. A `never` field has
no result edge; a `never` receiver keeps its existing field-lookup error. Required
fields and resolved static/intrinsic symbols retain their separate paths. These
links use the shared edge budget without proving full field provenance or changing
loan authority.
Ordinary local and runtime-field reads now retain distinct raw-source roots for
narrowing. The checker records whether that invocation inserted a conversion;
unchanged values forward from source completion, while changed values pass through
a conversion stage before the caller result. Direct `never` sources have no result
edge; conversion to `never` has a conversion stage but no result edge. Field loads
and call-return conditions remain before narrowing, and outer expected conversions
remain after it. Mutable observations, guards, type/loan checks and required reads
are preserved. Projected-borrow traversal retains its separate builder. These
bounded links record ordering without granting narrowing or ownership permission.
Raw ordinary local reads retain their resolved local and canonical emitted-slot
storage IDs at the exact source point. Entry reaches the storage-read stage, then
normal completion before narrowing and outer expected conversion. A `never` local
has no normal-result edge. Reference-valued locals retain their own cell identity;
explicit dereference loads remain separate. These bounded read stages preserve
initialization, ownership and control checks without replaying initializers or
inferring pointee reads. Invalid identities and exhausted shared edge budgets
publish no read operation. Runtime file-module values reuse those bounded read
stages at their existing expression roots, preserving module identity before field
or primary consumers. Aliases share the module storage without replaying startup.
Required primary folding and static symbols retain their separate paths; runtime
module value reads inside functions keep their B001 gate. Module alias declarations
and required scalar inputs inside functions retain their existing behavior.
Ordinary scalar literals and resolved constants retain exact construction roots,
scalar kinds, numeric widths and fixed null/boolean/integer payloads. Entry reaches
construction and then result availability before expected conversion. Signed integer literals
keep their direct path; groups and unchanged wrappers do not duplicate leaves. Metadata retains no
text payloads. Core/static aliases follow lexical resolution, and ordinary bindings
remain storage reads. Required evaluation and shared probe constructors gain no
runtime leaf stages; formatting text keeps its existing absent source entries.
Invalid shapes and exhausted shared budgets publish no scalar leaf operation.
Resolved static Heap values also retain exact roots, nominal Allocator identity
and handle/result stages before expected conversion, call arguments or temporary
materialization. Module aliases preserve resolution; ordinary handle bindings
remain local reads. Required evaluation and hints gain no runtime handle stages.
The operation represents availability of the static handle, not resource allocation.
Nominal-type validation and shared-budget failures publish no partial operation;
existing borrow lifetimes, conflicts and unsupported member/equality rules remain.

Emission reports retain exact input and target identities, Value/Primary/Field
projections, optional composition local/count, field names, canonical alias storage
and control. Each target visit and statement completion is observed independently.
Initializing a slot does not exit its scope or publish the whole block; tail effects
and failures still follow. Stopped inputs and disconnected later statements produce
no observation. Required/type-only emissions retain their separate paths.

Validation uses EmitIds and the existing emission-source registry, without inventing
Operation ports. It checks complete statement/input roots, inherited matcher lifetime
sites, lexical target ancestry, composition bounds, aliases and exact ordered edges.
Foreign targets, cycles, duplicate slots and conflicting metadata are rejected before
publication. Target descriptors and visit flags cost two shared payload entries per
target, plus UTF-8 field-name bytes. The 65,536-target cap, 262,144-byte name cap and
shared work/map/payload limits precede copying. Duplicate visits merge flags without
another payload copy; failure returns no partial collection. These structural records
do not infer emitted values, reachability, ownership authority or proof outcomes.

Ordinary block reports use BlockId keys distinct from operation PointIds. Each
retains its owner, parent, source span and shallow checked completion/result shape,
with independent normal and result visit flags. Empty program and function bodies
keep their own root identities. Partial records retain their checked field counts;
unsupported or oversized shapes remain Other without copying their types.

Validation checks exact root/parent ownership, registered enclosing bodies,
contained nested/function spans, statement sites, sequence adjacency and endpoint
order. Synthetic program-root statements retain their separate file spans.
Unknown statement slots remain barriers. A structural normal visit can coexist with
a checked Never shape; only a normally completing checked block has a result edge.
Emitted-slot initialization, later tail effects and result availability stay distinct.
Dispatch retains its own reports, and required-only blocks add no runtime reports.

The 65,536-body/count cap applies at capture. Operation and block reports share the
262,144-record map limit and existing work budget; entry and call-graph bounds remain
separate. Fixed-size block records add no variable payload copies. Duplicate visits
merge flags, while conflicting identities or exhausted budgets return no partial
collection. These reports do not identify slot values, join contributing emissions,
prove execution, extend borrow authority or evaluate proof outcomes.

Checked result layouts retain an explicit primary and ordered field slots, with
exact names, mutability and shallow shapes. Stopped and unknown layouts are distinct.
Capture bounds each layout to 65,536 slots including its primary and 65,536 name
bytes, with total caps of 262,144 slots and 262,144 name bytes. Checks precede copying;
duplicate capture does not charge those persistent totals again.

Result-source reports attach observed initialization candidates to immutable scalar
slots after ordinary BlockResult or validated dispatch-result observations. Each
candidate retains the exact EmitId, emission statement and target index, preserving
primary/field composition projections.
Joins use checked block and field identities, including named outer targets;
program/function roots gain no caller link. Ordinary consumers retain their
validated block-expression endpoint.

Dispatch rows retain an explicit dispatch origin instead of an ordinary consumer.
They require matching report/producer headers, checked normal completion and body
layout, the original synthetic receiver prefix and every stored sequence site/edge.
The enclosing owner and body/span containment are checked too. A bounded transient
dispatch index charges payload before growth; ordinary and dispatch rows reuse the
same emission/history construction. Dispatch bodies add their own candidate roots
without becoming ordinary block observations or consumers. Receiver initialization,
dispatch result and emission-target visits remain independent.

Target-initialization flags are independent of emission-statement completion.
Candidates can include discarded paths whose value shape differs from the completed
slot. Valid targets absent from the checked layout create no slot. Mutable slots,
mutable-alias histories, aggregates and unions remain unknown. Empty candidate sets
do not establish implicit null, initialization completeness or a selected value.
These are structural links, with no value-domain, ownership or proof inference.

Candidate-input reports now retain the original emission input PointId and its
Value/Primary/Field projection, keyed by block, slot and candidate position. Each
descriptor keeps the candidate's EmitId, statement, target index and owner. Checked
result headers, immutable scalar slots, exact emission reports and observed target
initialization are qualified before publication. Statement result and block normal
visits are independent of target initialization and result availability.

Empty and Unknown histories remain in the existing result map and produce no input
descriptors. Multiple candidates keep separate original positions. Discarded-path
inputs can differ from the completed slot's type; qualification never infers an
input type from that slot or chooses a contributing candidate. This report does not
follow source points or forward field results.

Composed candidate inputs additionally retain an optional qualified source Slot
from an existing `Emission(EmitId)` slot-use link. Link owner and primary/field index
must match the checked candidate and producer. Shared source qualification resolves
the original block and validates its complete count/name layout, including target
suffixes with no observation. A missing link remains unknown, while a link attached
to a direct Value input is invalid; direct values never become slot-zero extraction.

Each composed source is resolved once per pass and cached with a shared payload
charge. Deep group/local/ascription chains are not replayed for every target. The
optional Slot stays in the existing fixed-size descriptor and adds no candidate
copies or map entries. Source slots retain their own Unknown, empty or multiple
histories. Independent target/result flags and discarded destination paths remain
separate; a source-slot association does not establish a selected value, runtime
reachability, borrow authority or a proof result.

Within one immutable report pass, checked block/emission IDs are cached after
validation, so a wide composed producer is not rescanned for every candidate.
Cache entries charge remaining shared payload; fixed-size descriptors reserve the
remaining combined effect/block/result/consumer/local/slot-link map capacity.
All lookups and traversal charge shared work. No type trees, names or candidate
vectors are copied. Late identity or budget failures publish no partial index or
remaining-budget update.

Candidate-source traversal first qualifies a borrowed graph view against every
stored input's original position, owner and complete checked descriptor. Missing,
extra or changed rows are invalid; even empty candidate lists require immutable
scalar slots. The graph view copies no result or candidate vectors.

An iterative walk starts from a known owner/Slot, retains every candidate position,
and follows only qualified source Slots. Direct points and unresolved projections
remain distinct terminals. Unknown and empty histories remain explicit boundaries.
An active-slot revisit records a cycle; a completed-slot revisit records sharing.
These markers neither select a value nor establish runtime execution or termination.

Entry reports retain one forest over their known result slots, sharing visited state
across roots so each slot expands once. Owners remain separate and layouts without
known slots produce no invented roots. Output, visited and pending storage share a
bounded allowance checked before every growth; lookups also charge shared work.
The report consumes remaining payload for retained visits and visited scratch after
graph qualification. Invalid identities and exhausted resources publish no partial
walk or remaining-budget update. Cycle and 2048-slot depth tests use seeded engine
graphs; checked-source tests separately cover real composition and opaque leaves.
Transparent record-consumer field forwarding, restart propagation and proof
outcomes remain separate.

Operation, block and result records share the map limit. Temporary source-index
rows/candidates, result-slot entries and copied candidates consume the remaining
operation-report payload budget; index names are borrowed from validated reports.
Shared work accounts for validation, lookup and copying. Duplicate observations
retain one source descriptor; any late failure preserves existing reports and
publishes no partial source map or remaining-budget update.

Validated ordinary block result consumers have a bounded reverse index to exact
BlockIds.
Direct owned field Operation ports reference the checked field slot at index+1,
with field counts, ordering, owners and availability revalidated. A field's normal
flag describes checked result availability; operation/result flags independently
record visits. Result-only field reports validate but add no Operation slot link.
Observed owned field results now have separate Normal-port source-slot associations.
They require checked normal availability, both operation/result observations and a
matching requalified Operation link. Missing links, operation-only/result-only rows,
Never fields and implicit shared loads produce no association. Direct calls,
reference loads and extracted field values retain their source-resolution limits.

Scalar fields of record-valued dispatch results use a separate body qualifier.
It resolves the exact dispatch through supported wrappers and requires an observed
result, matching tagged result row and validated body/sequence/layout identities.
The body must have a checked record shape. Initialization remains independent of
result observation, and no ordinary block consumer is registered for the dispatch.

Field-slot lookup checks the complete field count, selected named-slot offset and
scalar shape. Its Operation link still requires an observed field operation; the
Normal source link additionally requires checked availability and both field visits.
Original Field descriptors, candidate positions and expanded visits retain the
dispatch body's slot identity. Mutable scalar histories stay Unknown. Shared loads,
calls and nonscalar selected slots remain opaque. Eligible record receivers use the
field-specific path described below. Ordinary block field lookup and record primary
projection rules retain their existing scope.
Conflicting field producers along dispatch input wrappers fail qualification.

These links reuse the existing map limits, root/field cache payload and work budget.
Repeated lookups share the exact field-point cache; two field points selecting one
slot remain distinct. Invalid identities or exhausted limits publish no partial
report. A field association neither selects a runtime value nor grants ownership,
lifetime or proof authority.

One lazy lookup indexes existing candidate-forest Root markers, validating owner,
slot bounds and uniqueness. It is built only after the first eligible field link,
charges remaining payload, and avoids rerunning a walk per field. The retained
Normal-port map reserves the remaining combined map capacity and all lookups charge
shared work. Late identity or capacity failures publish no partial map or budget.
The source slot retains its Unknown, empty or multiple-candidate history; this link
does not choose a value, establish reachability or make Field results transparent.

Stored field-result lookups now requalify the retained Normal association against
the producer, Operation source link and forest root. A borrowed per-pass context
caches validated fields and roots, charging remaining payload before growth. Missing
associations stay opaque; cached lookups retain owner/slot agreement checks.

A separate direct-input resolver follows explicitly registered groups, eligible
immutable local initializer reads, observed non-projecting Forward coercions,
normal unchanged narrowing and normal unchanged ascriptions. It validates
point/body/owner identity and rejects conflicting producers and cycles. Groups,
coercions and ascriptions share their existing validators. Ascriptions require
exact operation registration and observed results; an operation visit is
independent. Missing results never create a source link.
The record consumer's field boundary is unchanged. Unregistered regions stay
opaque, and stored Normal edges do not invent completion or a source association.

Read forwarding reuses the existing eligibility, canonical-storage and special-cell
checks. Observed read headers and exact Bind/input, owner, site and parent identities
are requalified. An initializer may belong to an outer lexical block in the same
owner; it is not a child of the read. These links retain the original read point
and initializer field without replaying initialization or adding evaluation edges.
Read and Bind control marks remain independent.

Scalar `$` reads use a dedicated receiver index and initialization qualifier.
The index retains each checked receiver local, owner and dispatch point, with its
shallow captured shape checked against the transferred HIR type. It includes stopped
and unobserved producers without inventing observations or ordinary Bind statements.
Each fixed index row consumes shared payload room and the index has a bounded row
count. Ordinary initializer forwarding continues to exclude synthetic receivers.

The generic receiver path requires matching observed read/storage and dispatch
headers, a scalar receiver shape, and an observed initialization. Checked point and
body ancestry must reach the same nearest dispatch within one owner. Ordinary nested blocks inherit `$`;
nested dispatch bodies introduce their own receiver. The nested dispatch's input
still uses the enclosing scope. Parent cycles, conflicting producers and stale
identities fail qualification. Result observations do not imply initialization,
and a stopped body can retain sources for earlier receiver reads. Scope traversal
is iterative, with its own 65,536-point bound and the shared work budget.
Matcher points carry condition spans, while their taken arms have separate spans.
Receiver scope validates a Match/Then transition against its registered True edge,
condition identity and checked statement site. Ordinary parents retain span
containment checks. This qualifies lexical metadata without evaluating the guard.

Wrappers, initializer jumps and scalar receiver input jumps share a 65,536-hop
scratch bound; group registry size and shared work are also bounded. Field/root
lookup caches retain their shared
payload charges across repeated reads of one field. Changed/unobserved narrowing, absent
results, Convert/projected/Stopped coercions, predicates, changed/stopped ascriptions,
mutable locals, parameters, emitted aliases, nonscalar receivers, temporary cells,
missing initializer evidence, calls and reference loads remain boundaries.
Original input and terminal field IDs retain the exact qualified route;
no deep type shapes are copied. Receiver links reuse the existing captured input
without evaluating it again, extending a lifetime or granting loan authority.

Owned scalar fields can additionally follow eligible record-receiver reads through
a dedicated wrapper target. It requires at least one qualified record-receiver hop
and initialization of the consuming dispatch; that dispatch's final result need not
be observed. Original source blocks and dispatches retain their existing result
qualification. The terminal field must have the exact record count and named-slot
offset and an immutable scalar shape. Generic/scalar lookup modes remain unchanged.

Record qualification reuses checked local eligibility and receiver indexing after
HIR transfer, including their nested mutation/reference/foundation exclusions. No
additional type tree or index is copied. Shared read-header and lexical-scope checks
retain exact local/input/owner/body identities, nearest receiver binding and guarded
scope transitions. Wrappers, initializer links and record receiver jumps share one
hop budget across both sides of each jump; cycles fail atomically.

Field Operation/Normal observations remain independent. Field-result caches and the
expanded graph requalify the same original source slots under shared map/payload/work
bounds. Mutable source reads, calls, parameters, shared loads and aggregate selected
fields retain their existing opacity. Required cases preserve nested/guarded reads,
source/tail order, scalar kinds, snapshots and shared loads, stopped-body P006 and
borrow-escape E303. These links add no loan, lifetime or proof authority.

Direct-source reports retain each original Value candidate's point and optional
field, scalar-block or scalar-dispatch descriptor at its existing block/slot/candidate
position. These alternatives are exclusive. They are collected after field-result
reporting and leave candidate inputs, composed sources and the
original forest unchanged. Combined map capacity and qualification-cache payload
bound publication; late failures return no partial map or remaining budget. Source
histories keep Unknown, empty and multiple candidates without value selection.
The original candidate forest remains an input to qualification and does not follow
these optional links.

Scalar-block descriptors retain the terminal consumer and primary slot 0. Shared
block qualification requires an observed result, checked normal completion and
exact owner, parent, sequence, endpoint and layout identities. The layout must
contain only one immutable unnamed scalar primary matching the body's result
shape. The ordinary record-primary projection API remains separate. A result visit
does not invent a normal visit. Missing consumer associations stay opaque;
contradictory retained observations fail. Record, union, list and reference results,
dispatches, calls and shared loads do not become scalar-block sources.

Scalar dispatch descriptors use a separate terminal mode through the same bounded
wrapper traversal. They retain the exact dispatch point and primary slot 0 only
after producer-specific result qualification and a matching tagged result row.
Record, union, list and reference dispatch results remain outside this scalar
consumer path. Synthetic receiver reads stay outside ordinary initializer forwarding;
no initialization or result observation is inferred from the other.

A separate expanded forest is collected after the direct-source map. It first
qualifies a borrowed view against every original Value candidate, point, owner and
qualified wrapper/initializer/receiver/field-result, scalar-block or scalar-dispatch route.
Missing, extra or changed descriptors are invalid. Qualification reuses bounded
field/root caches and consumes the same remaining payload as traversal; no input
or history vectors are copied.

Resolved direct sources produce explicit Field, Block or Dispatch visits retaining
the original candidate position and input descriptor alongside the terminal producer
and source Slot. The Value projection stays intact. An absent optional source
remains a direct terminal. Field, block, dispatch and composed edges use the
same iterative owner, active/completed, pending/visited/output and work checks.
The expanded forest shares visited state
across roots and retains Unknown, empty, multiple and discarded histories without
selecting a value. Late failures publish no partial forest or remaining budget.
Control marks, mixed initializer cycles, diamonds and exact depth/resource bounds
are seeded structural tests; source cases separately preserve typed and ascribed
field copies, composition and tail order across owners, conversions, primary
extraction, mutable snapshots, shared loads, empty results, stopped tails and ordinary
initializer, ascription, immutable-assignment and duplicate-field rejection.
Scalar-block cases also preserve empty results, scalar kinds and widths, nested
copies and stopped inputs. Seeded 2048-slot chains, mixed cycles and exact live
storage/work limits qualify the traversal engine separately from source behavior.
Those cases do not establish proof outcomes or make opaque producers transparent.
Dispatch source cases additionally pin receiver-once and tail order, nested `$`
scope, owned/shared permissions, stopped receivers/bodies and shared-store E305.
Receiver input cases also preserve typed copies, inherited and nested `$`, field/
block/dispatch tail order, stopped-body P006 and receiver-borrow escape E303.
Record-dispatch field cases also preserve field/tail order, typed copies, composed
records, scalar widths/kinds, mutable snapshots, shared reads, missing-field E201
and stopped-tail P006. Broader record-receiver consumers, function returns and
aggregate provenance remain separate. Proof evaluation remains unimplemented.

Observed unary, binary and coercion primary Projection ports reference slot0,
keeping binary steps distinct and coercion step0 explicit. Every recorded
projection/operation/result stage is validated;
operation or result flags alone do not create a primary link.

Slot links retain identities only. Owning effects keep their flags, and result
sources keep unknown or multiple-candidate state without extra copies. Inputs must
resolve to a validated block consumer, directly or through explicit group identities
and qualified Forward/unchanged narrowing/ascription wrappers or immutable local
reads. Extracted Field values, reference loads, calls, changed ascriptions and
unclassified regions remain outside this record-consumer resolution. The Normal
field-result associations above are separate from transparent input forwarding.
Unary and binary consumers additionally qualify scalar primaries of record dispatch
results through a dedicated slot-zero path. It requires an observed dispatch result,
exact tagged body/layout identities, and an immutable unnamed scalar primary matching
the projected operand's kind, width and signedness. Ordinary `primary_slot` remains
separate. Each owning effect is requalified before its explicit projection inputs
are considered; operation/result visits alone add no link.

Unary projections use step zero. Binary projections preserve both operand positions
and compare the source shape against each operand type, including comparisons whose
result type is boolean. Each source result and projection observation is independent;
a left projection can survive a stopped right operand without claiming operation or
result availability. Dispatch initialization is not inferred from its result visit.
Empty and multiple histories keep their meaning, and arithmetic result values remain
opaque. Full-record equality adds no primary projection; nonscalar primaries, calls,
reference loads and mutable reads retain their existing boundaries.

Scalar binary projections also follow eligible record receivers through the shared
receiver-body lookup. Each original operand index and scalar kind is preserved,
including comparisons whose result is boolean. The source must have an immutable
unnamed slot zero of the same kind, width and signedness. Each original source result
and consuming receiver initialization is required independently; consuming dispatch
results, binary operation/results and the other operand's projection imply no link.
Projection-only reports need no binary-operation registration. Inner coercions keep
their own ports, and arithmetic results remain opaque.

Both operand positions, nested/guarded scope, separate owners, empty/multiple
histories and stopped-right prefixes have structural coverage. Late corruption,
missing evidence, mixed receiver/initializer cycles and exact map/work limits preserve
atomic reports without new payload or proof authority. Required cases preserve
receiver/source/tail order, scalar arithmetic/comparisons, mutable snapshots, shared
loads, full-record/reference/list/union equality, stopped-right P006, checked overflow
P002 and width-mismatch E213.

Unary-owned projections also follow eligible record receivers. Unchanged explicit
record ascriptions retain the record until unary processing, while bare operands may
project through an inner coercion. Capture and type hints are unchanged; each owner
keeps its original port. Unary step zero requires an immutable unnamed source slot
matching the scalar kind, width and signedness. The source result, receiver
initialization, observed ascription result and unary projection remain independent
of unary operation/results and consuming receiver results. Projection-only reports
need no unary-operation registration.

Negation, boolean not and `bits.not` retain their domains and checked behavior.
Earlier links survive stopped bodies; mutable/borrowed/call/parameter and changed
receiver paths remain opaque, as do arithmetic results. Multiple source histories
select no value. Stale headers/layouts/ascriptions, missing evidence, mixed cycles,
independent control and exact map/work checks preserve atomic reports without new
payload or proof authority. Required cases cover source/receiver/tail order, widths,
snapshots/shared loads, stopped-body P006, checked overflow P002, unsigned-negation
E222 and unproven-ascription E208.

Output, list, composed-emission and coercion dispatch links are described below.
Projected coercions do not become transparent wrappers. Source cases preserve
receiver/tail order, scalar kinds and bare arithmetic results, guarded `$` scopes,
unsigned-negation E222, stopped-right-operand P006 and checked primary-negation P002.
Runtime primitive binary operand hints now type block and dispatch primaries while
allowing inferred named fields. Grouped constructors and nested primary composition
retain those fields and their existing coercion boundaries. Explicit scalar/record
annotations remain whole-result constraints; a dispatch receiver keeps its original
unhinted type. Primary widths, initialization and duplicate-field checks remain exact.
Existing scalar capture and work counts are preserved. New required cases cover
unannotated operands, source/receiver/tail order, snapshots/shared loads, scalar kinds,
stopped-right P006, checked overflow P002 and ordinary E216/E207/E204/E205 rejections.
The earlier ascribed order case remains unchanged. Shared-reference operand hints
also retain named fields. Shared forwarding, reborrow sites and stopped-reference
operations reuse ordinary expected-value conversion; receiver referent types, lifetime
checks and live-borrow conflicts stay checked. Records derived from exclusive
reborrows retain the existing B001 boundary for exclusive ancestry.

List equality keeps complete operand shapes through groups, ascriptions and forwarding
blocks/dispatches. A list and a record are different aggregate shapes and reject with
E222, even when the record has a matching list primary. List/list comparisons retain
element context and capacity; record/record comparisons retain every field. Compatible
scalar/reference/list operands keep exact capture and work. Required cases cover reference address
equality, same-shape list/record equality, source/receiver/tail order, stopped-right P006
and E207/E302/E303/E222 rejections.

Ordinary block and direct dispatch reference-primary slot links remain structural
evidence. Body shapes and binary classes retain exact shared scalar referents:
Null/Bool/Int/Float/String, including numeric widths and signedness. Observed binary
and coercion projections can link to dispatch slot 0 only when that descriptor matches
the checked immutable unnamed primary and the dispatch result is observed. Grouping and unchanged
ascription qualification preserve exact owners and origins. Initialization, projection,
operation and result visits remain independent; a stopped reference conversion cannot
make later operations observable just because its final type is non-Never.

Reference histories remain Unknown, including multiple guarded emissions. Generic
initializer forwarding still excludes reference-bearing records. Whole-record
forwarding, composed receiver emissions and nonscalar referents remain separate.
Missing evidence stays opaque;
stale identities, malformed widths, cycles and exhausted map/work limits publish no
partial collection. The descriptors copy no recursive types and add no variable
payload. Existing reference address/order/panic and E207/E302/E303 conformance cases
cover the unchanged language behavior; internal tests qualify these structural links.
Short-circuit, required-evaluation, union and exclusive operand contexts retain their
prior paths. No compatible slot grants storage provenance or loan authority.
Program/function roots gain no caller provenance or execution claim.

Coercion-owned shared-reference projections retain step zero and the original scalar
referent descriptor before conversion, including contextual ascribed binary operands,
annotated bindings and function returns. Forward projection creates no conversion
operation. Convert projection-only visits need no operation registration; observed
conversion/result visits do. Projected coercions remain opaque to generic forwarding.
Stopped whole shared inputs retain entry-only reborrow metadata with no acquisition
site; projecting a Never primary retains a Stopped coercion. Returning that impossible
primary as a reference keeps the existing borrow-origin B001 gate, whose checker tests
are structural evidence only. Two required source cases verify ascribed reference
address equality, nullable conversion, receiver/body/tail/return order and stopped-body
P006 in debug/release. Reference formatting remains B001 and requires its own language
implementation before output-owned reference source qualification.

Binary-owned and coercion-owned shared scalar reference primaries can also link through
record receivers.
The checked dispatch and receiver index retain matching optional descriptors. Admission
requires an exact scalar referent and immutable, reference-free other fields, using the
existing bounded type walk. Ordinary local eligibility remains unchanged; named stored
records and copies do not gain receiver forwarding. The descriptor adds no index row
or variable payload and is checked again against the resolved source body's primary layout.

Typed receiver hops require observed initialization and preserve exact owners, guarded
and nested scopes, and dispatch boundaries. Original source results remain required;
the consuming receiver's result and consumer projection/operation/result observations
stay independent. Reference histories remain Unknown. Stale descriptors/types, crossed
dispatch scopes, cycles and exhausted map/work limits publish no partial map. Required
cases cover source/body/tail/nested/function order, address equality and stopped-right
P006 in both profiles. `$ == p` can own a binary projection; `p != $` under a shared
reference context projects earlier in `Effect::Coercion`. Both retain their own ports.
Coercion receiver links cover exact Forward and nullable Convert contexts, typed copies,
unchanged ascriptions, guarded/nested receivers and function returns. Projection-only
Convert observations need no operation registration; conversion/result observations do.
Stopped receiver inputs and unreachable suffixes gain no later coercion observations.
Projected Never keeps its separate Stopped descriptor. Additional required source cases
verify typed/nullable copies, returned reference identity, receiver/tail/function order
and panic after an earlier copy. Ordinary stored copies and
ineligible receiver types remain separate. No source link grants value provenance or
loan/proof authority.

Owned scalar field operations can also link through these receivers. Field capture and
reports retain the original shared scalar primary kind, width and signedness. Implicit
reference loads retain no descriptor; explicit dereferences keep their separate input
producer and remain opaque to receiver-source lookup. Matching the descriptor against
canonical receiver eligibility and the source body's primary precedes named-slot
selection. The selected field must be immutable and scalar, with the exact checked
index/count and normal-completion agreement.

Operation links require an observed field operation. Scalar field-result and candidate
links additionally require an observed normal result; result-only reports create no
operation link. Original source results and receiver initialization remain required,
independently of receiver completion. Reference primary histories stay Unknown, while
scalar field histories reuse existing candidates without selecting a runtime value.
Stale metadata, crossed scopes, cycles and exhausted map/work/root budgets publish no
partial maps or expanded traversal. Capture work is unchanged; reports add no variable
payload, and result lookup charges the existing root index. Required cases preserve
field kinds, groups/ascriptions, emitted scalar values, source/receiver/nested/function
order and panic after an earlier field read. Reference loads,
mutable/reference-bearing fields and nonscalar selected fields or referents stay separate.

Composed emissions also resolve source slots through these receivers. `Composition`
retains the synthetic source local, field count and exact optional shared scalar
primary kind. Effect reports validate the descriptor without adding variable payload
or capture work. Typed receiver qualification preserves canonical storage, scopes,
owners, source results and receiver initialization. Before linking any target, the
complete source layout must match the captured primary, field count and target names,
including unobserved suffixes. Each initialized Primary/Field projection keeps its
own emission port and source slot; receiver and destination completion stay independent.

Candidate collection and both source forests revalidate the same emission qualifier.
Scalar fields retain their candidate histories; reference primaries and other unknown
slots stay Unknown. Missing evidence suppresses only its link. Stale types, projections,
aliases, storage, crossed scopes, cycles and exhausted map/cache/work budgets publish
no partial report. Duplicate visits and independent control flags preserve the same
links. Required cases cover reference identity, named/nested scopes, source/body/copy/
receiver/function order and P006 after a reached composition. Generic receiver
forwarding and reference formatting remain separate; these structural
links grant no additional loan authority, value provenance or proof outcomes.

Owned scalar fields also resolve through immutable local records whose primary is a
shared scalar reference. Bind capture retains the exact scalar referent and field count
without copying recursive types. A separate initializer index rechecks the transferred
Program type, original Bind/input/owner identities and canonical storage. Mutable locals,
emitted aliases, parameters, synthetic receivers and temporary cells remain excluded.
Each retained row consumes shared report room; bounded type work and replay checks
reject stale descriptors without changing ordinary local eligibility.

Typed local traversal follows observed, normally available reads through qualified
Bind roots, copies, groups and unchanged wrappers. Each typed hop matches the consumer's
primary/count descriptor and validates the original lexical owner and enclosing scope.
The final block or dispatch must publish its result and retain a complete immutable
layout, including unselected fields. Unknown inputs, calls, loads and copies of receiver
cells remain opaque. A missing index, Bind or read observation suppresses that link.

Field operation/result visits and source initialization/publication remain independent.
Existing field-result maps, candidate roots and expanded traversal revalidate these
sources; reference histories remain Unknown. Stale metadata, unrelated scopes, cycles
and exact row/room/map/root/work/hop limits fail atomically. Required source cases
preserve original evaluation order through stored copies, aliases, ascriptions,
guarded/nested/function scopes and P006 after an earlier field read. Pointee provenance,
loan authority and proof outcomes remain separate.

Composed emissions now reuse the same typed local source qualifier. The captured
`Composition` primary/count descriptor must match every initializer/read hop and the
original block/dispatch result. Complete source layouts and all target names,
projections, aliases and canonical storage are validated, including unobserved suffixes.
Each initialized target links to its own original source slot; source publication,
source initialization and destination completion remain independent.

Candidate collection and both source forests revalidate these links through the same
emission qualifier and shared source cache. Reference and nonscalar histories stay
Unknown; multiple scalar histories remain distinct, and extra destination fields do
not alter source indices. Missing evidence suppresses only the affected links; stale
identities, unrelated scopes, mixed cycles and exact map/cache/work/hop limits reject
atomically. Duplicate observations and independent Bind/read/emission control retain
the same links. Required cases preserve single source evaluation, reference identity,
stored copies, extra fields, named/guarded/nested/function order and P006 after a reached
emission. Receiver copies and other shared local consumers remain separate.

Coercion-owned shared scalar reference primaries now resolve through these local records.
Capture retains an optional original record field count before expected-value projection;
the existing primary shape retains the exact referent kind, width and signedness. Counts
are bounded and validated at capture and every independent report stage, including replay.
They copy no recursive types, add no variable payload and grant no local eligibility.
Non-projecting, scalar, nonscalar-reference and stopped primary shapes retain no count.

An observed step-zero coercion projection can use the typed local primary qualifier only
when the count, referent and complete immutable source layout agree with the original
Bind/read chain. Source publication remains required independently of source initialization
and coercion conversion/result visits. Projection-only Convert observations need no
conversion-operation registration; operation/result observations retain that requirement.
Stored copies and unchanged wrappers preserve original owners and lexical scopes.

Missing count/index/Bind/read/source evidence suppresses only the affected link. Stale
counts, types, unselected layouts, unrelated scopes and mixed cycles reject atomically.
Exact map/work/hop limits, duplicate observations and independent Bind/read/source/coercion
control have structural tests. Required cases preserve typed and nullable copies,
guarded/nested/function order, returned reference identity and P006 after an earlier
projection. Reference histories stay Unknown. Receiver copies, pointee provenance,
loan authority and proof outcomes remain separate.

Binary-owned shared scalar reference primaries also resolve through immutable local
records. Capture retains two optional original field counts, using only the operands
whose primary projections belong to that binary. Each original HIR record wrapper's
referent must match its projected input class. Counts are bounded and replayed with
both the operation and sequence records; scalar primaries, full-record equality and
earlier coercion-owned projections retain no counts and gain no duplicate projection.

Independent binary reports preserve the counts and original step indices. Observed
projection ports use the typed local qualifier with exact counts, referents, Bind/read
roots, source publication, complete immutable layouts, owners and scopes. Source
initialization, projection, operation and result remain independent. Shared expected
typing can leave a stopped operand with a normal final type; only actual projection
observations produce links, and stopped operands do not establish operation/results.

Late count/type/operand conflicts, unselected layouts, unrelated scopes and mixed cycles
reject atomically. Missing evidence preserves earlier links, while exact map/work/hop
limits, duplicate visits and independent Bind/read/source/binary control retain their
existing bounds. Required cases preserve reference identity, both operand orders,
full-record equality, copies, guarded/function order and P006 after a reached left
projection. Reference histories remain Unknown; broader value/proof authority remains
separate.

Owned scalar fields also resolve through shared-reference record receivers initialized
from immutable local records and stored copies. Receiver qualification retains the
exact primary/count descriptor from the original dispatch header without new payload.
The field-specific traversal matches that descriptor before following any typed local
initializer. Direct nested receivers may precede the local chain; receiver jumps stop
once that chain begins, keeping copies of receiver cells opaque.

The final source must publish its result and retain a complete immutable layout,
including unselected suffix fields. Canonical Bind/read roots, original owners and
lexical/receiver scopes remain mandatory. Source initialization/publication, receiver
initialization/result and field operation/result observations stay independent.
Field-result maps and expanded source forests revalidate the same qualifier; missing
evidence suppresses only its link, while stale maps still reject until rebuilt.
Removing dispatch publication also invalidates its retained upstream result map.

Late counts, referents, layouts, sibling scopes and mixed cycles reject atomically.
Exact map/root/hop/work limits and independent Bind/read/source/receiver/field control
have structural regressions. Required cases preserve source/copy/receiver/nested/function
order, scalar field values and P006 after a reached field read. Reference histories
remain Unknown. Ordinary local eligibility and loan/proof authority retain their
existing boundaries.

Composed emissions reuse the same exact receiver qualifier through immutable local
inputs. The original `Composition` primary/count descriptor must match every receiver
and typed-local hop. Complete source and target layouts preserve names, projection
indices, aliases and canonical storage, including unobserved suffixes. Each initialized
target links to its original source slot; extra destination fields do not shift those
source indices. Source publication, receiver initialization, individual target visits
and destination completion remain independent.

Candidate collection and both source forests revalidate those links. Multiple scalar
targets share one qualified source cache entry. Missing evidence preserves earlier
links; stale maps reject until rebuilt with unresolved projections. Reference and
nonscalar histories remain Unknown, while multiple scalar histories stay distinct.
Exact map/cache/forest/work/hop limits, duplicate visits and independent
Bind/read/source/receiver/emission control have structural regressions. Required source
cases preserve reference identity, extra fields, named/guarded/nested/function order
and P006 after a reached composition. Copies of receiver cells and broader value/proof
authority remain separate.

Coercion-owned shared scalar primaries also resolve through these receiver inputs.
An observed step-zero projection uses its original optional record count and exact
referent with the same receiver qualifier, then links immutable source slot zero.
Present counts must agree with every receiver/local descriptor and the complete source
layout. Missing counts suppress local receiver links while preserving existing direct
receiver fallback; incorrect present counts reject both paths.

Source publication, receiver initialization and coercion projection/operation/result
observations remain independent. A projection-only Convert report needs no conversion
operation registration; observed operations/results keep that requirement. Complete
layouts, canonical Bind/read roots, owners and scopes remain mandatory. Stale counts,
referents, suffixes, scopes and cycles reject atomically; missing evidence preserves
earlier links. Exact map/work/hop limits, duplicate visits and independent
Bind/read/source/receiver/coercion control retain their existing bounds.

Required cases preserve typed/nullable copies, returned reference identity, guarded/
nested/function order and P006 after a reached projection. Reference histories remain
Unknown. Copies of receiver cells, ordinary local eligibility and loan/proof authority
retain their existing boundaries.

Binary-owned shared scalar primaries now use the same counted source selector through
immutable local receiver inputs. Each observed operand retains its original projection
step, record count and exact referent. Present counts must match receiver/local descriptors
and complete immutable layouts before linking source slot zero. Missing counts suppress
local receiver links while retaining direct receiver fallback; wrong present counts reject.

Source publication, receiver initialization, operand projections and binary operation/result
observations stay independent. Stopped expected typing can retain normal final operand
classes without observed evaluation. Only reached projections link. Earlier coercion-owned
operands, including explicit receiver ascriptions, keep their own ports, and full-record
equality gains no primary projection.

Late operands, counts, referents, layouts, scopes and mixed cycles reject atomically.
Missing evidence preserves earlier links; exact map/work/hop limits, duplicate visits and
independent Bind/read/source/receiver/binary control preserve the same bounds. Required
cases retain reference identity, full-record comparisons, source/receiver/nested/function
order and P006 after a reached left projection. Reference histories remain Unknown;
broader value, loan and proof authority remain separate.

Owned scalar fields now resolve through immutable copies of shared-reference receiver
records. The `SharedCopies` traversal mode can alternate qualified typed-local and receiver
hops in either order. Each hop retains its exact primary/count descriptor, canonical
Bind/read/storage identity and original lexical or receiver scope. A copy created under
one receiver can be read inside another receiver's body; its source is validated where
the copy was initialized. Canonical receiver cells remain excluded from local initializer
indexes, and generic eligibility and the other traversal modes remain unchanged.

Source publication, copy binding observation, receiver initialization and field operation/
result visits stay independent. The final source must retain a complete immutable layout,
including unselected suffixes. Field-result maps and expanded forests revalidate the same
qualifier. Missing observations preserve earlier links, while stale maps reject until
rebuilt; removed dispatch publication also invalidates retained upstream result reports.

Descriptor/storage/layout faults, crossed scopes and mixed local/receiver cycles reject
atomically. Exact map/root/work/hop bounds and independent Bind/read/source/receiver/field
control have structural regressions. Required cases preserve source/copy/ascription order,
fields under nested receivers, function owners and P006 after reached reads. Reference
histories remain Unknown. Broader value, lifetime, loan and proof authority remain separate.

Composed emissions now share this bounded copy-body qualifier. Each initialized primary
or field target uses the original `Composition` primary/count descriptor and its exact
source slot. Full source and target layouts must agree, including unobserved suffixes,
field names and canonical destination storage. A copy's original receiver scope remains
independent of the scope where composition occurs.

Source publication, copy binding, receiver initialization, individual target observations
and destination completion stay independent. Candidate collection and both source forests
revalidate the same qualifier; multiple targets reuse one bounded source-cache entry.
Missing observations preserve earlier links. Stale candidate links must be rebuilt,
while removed publication or target initialization also invalidates retained result reports.
Reference and aggregate histories remain Unknown, including through composition chains.

Structural checks cover stale descriptors/storage/layouts, crossed scopes, mixed cycles,
exact map/work/hop/forest budgets and independent control observations. Required source
cases preserve named-target composition, copy/ascription/nested/function order and P006
after a reached composition. Canonical receiver cells remain excluded from initializer
indexes. Generic eligibility is unchanged.

Coercion-owned shared scalar primaries now resolve through immutable receiver copies.
The counted coercion branch uses `shared_copies_primary_slot`, which selects source
slot zero through the same bounded copy qualifier. Each hop retains the original source
kind/count, canonical Bind/read/storage identity and lexical or receiver scope. The full
immutable layout must agree, including unselected suffixes. Missing counts suppress copy
links while retaining direct receiver fallback.

Source publication, copy binding observations, receiver initialization, projection,
conversion and result observations remain independent. Projection-only Convert reports
need no operation registration; conversion or result observations still require it.
A retained coercion report with no observed stage rejects. Missing evidence suppresses
only its source link, preserving earlier links and existing reports.

Structural checks cover stale counts/referents/storage/layouts, crossed scopes, mixed
cycles, exact map/work/hop limits, duplicate visits and independent control. Required
cases preserve reference identity, nullable conversion, copy/ascription/nested/function
order and P006 after reached projections. Reference histories remain Unknown; generic
eligibility and receiver-cell exclusions remain unchanged.
These links add no value, lifetime, loan or proof authority.

Binary-owned shared scalar primaries also resolve through immutable receiver copies.
The counted binary branch uses one bounded copy traversal after the ordinary block and
dispatch checks. Each operand retains its original field count, referent kind and
projection port.
Raw left and right operands can own projections; grouped or ascribed operands may already
project through an earlier coercion. Full-record equality retains the complete shape and
gains no scalar primary link. Missing counts suppress copy links while preserving direct
receiver fallback.

Source publication, copy bindings, receiver initialization and operand/operation/result
observations remain independent. Projection-only observations require no operation
registration; operation/result observations still require it. Empty retained reports
reject. A copy used beneath another receiver retains its original scope and storage.
Full immutable layouts include every suffix, even when only the primary is selected.

Structural tests cover both ports, stale operands/counts/referents/layouts, canonical
storage, crossed scopes, mixed cycles and exact map/work/hop limits. Missing evidence
preserves earlier links, and late failures leave existing reports and edge counts intact.
Required source cases preserve address identity, full-record equality, ascription ownership,
copy/nested/function order and P006 after a reached left projection. Reference histories
remain Unknown; generic eligibility and receiver-cell exclusions remain unchanged.

The obsolete local-only and receiver-first traversal modes and their four wrappers
are removed. The shared copy qualifier retains the same source links, identity checks,
original scopes and missing-observation behavior. Ordinary block/dispatch/receiver modes
and missing-count direct receiver fallback are preserved. Mutable, parameter and call
sources remain opaque, and reference histories remain Unknown.

Work charges follow the traversal that runs. Representative isolated lookup charges
change from 579 to 379 for a local, 2476 to 1429 for a copy, and 759 to 796 for a receiver
read; the receiver path now checks shared-local eligibility too. These are structural
work units, not runtime timings. Exact work limits on both operand ports, shared map/hop
limits, duplicate visits and atomic failures retain dedicated regression checks.

The shared map cap also covers the reverse index and slot links. These fixed-size
records consume no variable payload; shared work charges validators and subsequent
lookups. Duplicate observations retain one link per port. Late failures publish
no partial maps and preserve the original effects, candidate reports and payload
budget. Seeded Never-field checks remain structural evidence, distinct from source
typing and observable execution.

Ordinary and composed AST groups now retain exact input, owner, block and span
identities alongside their existing region edges. Required-only checking keeps
its old edges without a marker. Shared-reference forwarding and statement/control
regions gain no group classification. Specialized list paths that flatten groups
retain their existing identities rather than synthesizing markers from spans.

Consumer resolution follows these markers and observed non-projecting Forward
coercions. Group validation checks completed Expr wrappers, Expr/And/Or children,
exact parent/owner/block identities, contained source spans and the original ordered
two-edge forwarding. A coercion requires an observed result, no primary extraction,
agreement with the checked descriptor and exact stage edges. Its child retains the
same span as the wrapper; equality of spans does not merge their identities.

Unchanged narrowing also forwards its exact input when checked normal availability
and an observed result agree. Reported input/owner/changed/normal/control metadata
must match the producer, and unchanged wrappers cannot have an operation visit.
Stage validation retains complete Expr children, equal spans, parent/block/owner
identity and exact edges. Changed, nonnormal and unobserved narrowing stays opaque.

Explicit ascriptions retain the actual changed decision from checked coercion,
including erased HIR wrappers. An unchanged, normally available ascription with an
observed result forwards its exact input after report/producer agreement and full
stage validation. Operation and result visits remain independent; a result does not
require an operation visit in the same report. Predicates, widening/changed forms,
stopped operands and missing results remain opaque. Operand spans stay distinct
from full suffix-expression spans. Direct, grouped and immutable-copy consumers
retain original field, primary and composed-emission source slots and owners.

Mixed chains retain one bounded visited set and shared work charges. Conflicting
group/coercion/narrowing/read/ascription/direct-anchor classifications, corrupt
identities and cycles fail.
Group registry and mixed-chain scratch bounds are 65,536 entries. Missing result
observations, Convert, projected Forward, Stopped, reborrows and shared-reference
regions remain opaque. Qualification copies no types, candidates or payload.

Typed initializer roots can now resolve through nested Forward/group chains to their
original block consumers. Ordinary narrowing wrappers lead to raw Read or Field
operations. Eligible Read operations now have a separate initializer lookup;
Field operations remain terminal. Following a field's wrapper does not follow
the field's input as though it were the extracted value. Direct narrowing-to-block
tests retain seeded structural evidence; ordinary read paths qualify their indexed
initializer separately. Structural resolution does not select candidate values,
infer call results or establish runtime completion, lifetime authority or proof outcomes.

Entry reports now retain a bounded set of type-eligible LocalIds directly from
the transferred Program types. Null, Never, booleans, numbers and strings qualify;
records, lists and unions qualify only when their children have no mutable fields,
references or opaque Foundation values. Mutable bindings are excluded too. The
classifier independently checks field mutability and follows borrowed type nodes
with an iterative 65,536-entry scratch bound and shared work charges.

The local count and every binding ID must match the transferred Program. Eligible
IDs consume the remaining combined effect/block/result/consumer/slot-link/initializer map
capacity; no type trees or candidates are copied and payload room is unchanged.
Failed identity, work or capacity checks publish no partial set. Parameters and
emitted aliases can be type-eligible: that does not establish an ordinary initializer,
ownership, completion or read provenance. Initializer admission remains separate.

Initializer indexing validates observed Storage headers before applying admission
filters. The narrow Bind qualifier checks exact reported and
captured owner/kind/local/storage/input/control metadata, local bounds and canonical
alias storage, completed statement/site identities and containing-body ownership.
It checks Entry(statement)-to-Entry(input), Normal(input)-to-Operation(statement)
and Operation(statement)-to-Normal(statement) edges in order. Raw Storage reports
retain their existing representation; writes receive no Bind qualification.

Matcher bodies can share their outer statement site. Qualification follows a
bounded parent walk to that exact site root, checking shared owner/block/site
identities and site spans. It does not require each point to contain its child:
matcher condition spans exclude their bodies. Synthetic module roots can have
empty outer-body spans, so body-span containment is not imposed. An initialized
local remains valid when its containing body later stops.

A qualified Bind with no initializer root retains an explicit unknown input and
must have exactly its Operation-to-Normal edge. Missing observations produce no
qualification; deleting the root while retaining old input edges is invalid.
All validation shares bounded work and preserves reports, payload and captured
registries on failure. Qualification alone creates no initializer authority,
value/proof result or read join.

Entry reports now index qualified ordinary initializers by LocalId, retaining only
statement, owner and optional outer input root. Eligible immutable locals must be
their own canonical storage and have no alias, parameter, receiver or temporary-cell
classification. Every Storage header is qualified before filtering, preserving
validation even for excluded Binds and writes. Both ordinary and shared initializer
collectors borrow parameter membership from retained function signatures. Before use,
the signature module validates the borrowed Program's root, local count, function/body
identities, ordered parameters and shallow result shapes against that context. Exact
reverse positions and registered parameter bindings remain checked. Bounded FunctionId
scratch rejects duplicate source owners independently of function-table order; parameter
sets are no longer rebuilt. These checks preserve existing local eligibility and leave
reference and aggregate histories Unknown.

A second statement for one admitted LocalId is a conflict, even if its owner/input
agrees. Missing roots remain indexed unknowns; absent observations create no entry.
Conditional declarations retain structural history without asserting execution.
The index consumes remaining combined fixed-map capacity, shares Flow work and
leaves variable payload unchanged. Rebuilds return a fresh map without charging the
old index again. Failures publish no partial map. Original wrapper roots are retained
for later consumer resolution.

Eligibility and initializer collection now precede slot-use extraction. Their
retained entries share its fixed-map budget; rebuilding eligibility also reserves
the existing initializer index. Each of these collectors excludes its own previous output
from the aggregate reservation. Rebuilds preserve reports and variable payload.

Observed canonical immutable Read operations can now resolve to their same-owner
indexed initializer. Qualification compares the full reported Read header with the
checked effect and revalidates the indexed Bind, local/storage IDs and exact root.
Normal availability plus the read's unconditional Next edge supports structural
forwarding; it is not a separate observed Normal visit or runtime completion proof.
Missing observations, indexes or roots remain unknown. Mutable/reference storage,
aliases, parameters, receiver/temporary cells and foreign owners do not gain links.

A read-to-initializer jump crosses statements, blocks and source spans within one
owner. Wrapper containment checks do not apply across that lookup. Mixed cycles,
producer conflicts and exhausted hop/work limits fail atomically. Owned field and
observed binary-primary ports retain their exact existing slot identities through
immutable copy chains. Unary projections already performed by expected-value
coercions retain the coercion's own port; no second unary projection is invented.

Coercion-owned primary consumers revalidate each actually observed Projection,
Operation and Normal stage against its checked producer. Input, kind, primary,
source shape and control headers must agree, along with exact identities and edges.
Only an observed projection selects the input and maps step0 to the original block's
slot0. Later operation/result observations never imply a projection.

Before expected-value conversion consumes the checked value, capture classifies its
record primary with the existing shallow Shape representation. The plan retains that
shape only when it actually projects a primary; other paths keep None. Projected
Never agrees with Stopped, while scalar, reference, list and union sources retain
their original kind independently of the converted target. Capture/replay, stage
validation, report merging and input lookup all requalify this contract. The fixed
descriptor copies no type tree or runtime value and adds no variable payload.

Observed scalar coercion projections can also link to a qualified dispatch result's
slot zero. The captured source kind must match the exact scalar layout, including
width and signedness. Conversion and result flags remain independent of projection,
as do dispatch initialization/result visits. Source shape alone establishes no visit.
Nonscalar/stopped primaries, parameters, calls and reference loads retain their source
limits. Ordinary block primary lookup is unchanged.

Forward and Convert projections preserve local unary, typed scalar and nullable
contexts. A Convert projection alone needs no operation registration; observing its
Operation or Normal stage requires the registered owner. Stopped projection-only
links have seeded structural coverage without asserting a completed runtime value.
Primary-extracting coercions remain opaque as value-forwarding steps. The collector
uses existing map/work bounds, retains one link per port, and copies no payload;
invalid stages or late failures preserve the original reports and links.

An ordinary typed list element may contain a standalone coercion; its source link
belongs to the coercion's Projection port. It does not create a list-owned projection.
The same separation applies when an operand coercion precedes a unary or binary
operation. Direct-value/Forward traversal still stops at projected coercions.
Source cases preserve typed and nullable copies, receiver/tail order across owners,
scalar kinds, mutable snapshots, reference/list primaries, incompatible-target E207
and stopped-source P006. These links grant no lifetime, loan or proof authority.

Scalar coercion projections can also reach an original source through eligible
record receiver reads. A shared body lookup requires at least one qualified receiver
hop, preserves checked scope and initialization, and requalifies the ordinary block
or dispatch source. Its immutable unnamed slot zero must match the captured scalar
kind exactly, including width and signedness. Original source results remain required;
the consuming receiver's result is independent of its initialization. Coercion
projection, conversion and result observations remain independent as well.

Coercion-owned, scalar unary/binary, output and contextual-list projections share this
receiver-primary path. Inner typed-element and operand coercions retain their own
ports; generic receiver forwarding and other consumer families keep their limits.
Mutable/reference/list-valued source paths remain opaque. Empty and multiple candidate
histories are preserved without selecting a value. Shared map/work bounds and atomic
failure apply without new report payload.
Structural checks cover stale shapes, owners, eligibility, mixed cycles and exact
budgets. Required cases cover aliases, nested receivers, scalar copies, source/tail
order, incompatible targets and stopped bodies; they do not establish proof answers.

Output-owned primary consumers retain each formatting part's original index,
including gaps for literals and scalar inputs. Sparse observed reports independently
validate prefix, projection, output and terminal flags against exact checked headers,
inputs and selectors. Terminal observations require registered operation ownership;
projection-only, output-only and panic-prefix-only reports remain distinct.

Each output receives one bounded allocation-free replay of its stored edge sequence,
preserving Next/Returned routes and the stopped boundary. All stored children are
validated, including checked suffixes after a stop; suffix edges and terminal/result
observations are never invented. Capture remains the authority for unique source
roots and formatting-type decisions. Replay compares descriptors with stored edges
without deriving source order from PointIds or rebuilding an input/edge collection.

The consumer streams only observed projected parts into the existing slot-use map,
mapping their original Projection ports to slot zero through qualified sources.
It preserves independent owners and unknown/opaque sources, shares insertion and
Flow limits, and consumes no extra report payload. More than two sparse projections,
stopped prefixes, duplicate visits and late failures retain their existing semantics.
Seeded stopped-record links establish structural coverage, not runtime completion.
No projection implies output/terminal observation or successful I/O.

Formatting capture now retains a shallow primary source shape before projection.
Literal entries remain absent and non-primary inputs keep no source shape. Exact
checked HIR shapes qualify registration/replay; stage selection, report merging and
edge replay preserve shape presence and stopped boundaries, including checked suffixes.
Scalar kinds retain width and signedness; union/Never descriptors keep their existing
formatting and stopping rules without gaining dispatch-source links.

An observed scalar output projection can link to a qualified dispatch result's
immutable unnamed slot zero. The captured source kind must match that slot exactly.
The link retains the original formatting part index and stays independent of prefix,
output and terminal observations and dispatch initialization/result visits. Projection
alone needs no terminal-operation registration. Mutable reads, parameters, calls and
reference loads remain opaque; inner coercions keep their own projection ports.
Shared map/work bounds apply without new payload. Source cases cover streamed
receiver/body/tail order, copies across owners, scalar formatting, mutable snapshots,
panic operands, stopped prefixes and ordinary errors in checked suffixes. Corruption,
cycles and exact budget checks establish structural evidence only.

Scalar output projections also follow eligible record receivers through the shared
receiver-body lookup. The original source's immutable unnamed slot zero must match
the captured kind, width and signedness. Each projection retains its original sparse
formatting index. Original source results and consuming receiver initialization stay
required independently of output writes, panic prefixes, terminal observations and
consuming receiver results. Projection-only reports need no terminal registration.

Earlier links survive stopped formatting parts and bodies; checked suffixes still
undergo complete producer validation. Inner coercions retain their own ports, and
mutable sources, calls, parameters, reference loads and nonscalar primaries keep
their limits. Empty/multiple histories select no value. Missing evidence, stale
headers/layouts, mixed cycles, duplicate observations, independent control and exact
map/work limits preserve atomic reports without new payload or I/O/loan/proof claims.
Required cases cover nested/guarded receivers, source/format/tail order, scalar and
nullable formatting, snapshots/shared loads, panic operands, stopped-prefix P006
and checked-suffix E201.

Contextual-list primary consumers retain original input indices and slot-zero links.
Whole-producer replay preserves exact sequences/endpoints, input uniqueness and all
checked suffix roots. Constant-work stage selectors then validate independent
projection, conversion, construction and result observations. Full report qualification
compares every root/plan, including unobserved inputs, with one replay per list in
the consumer pass. It copies no input vectors or candidate payload.

Construction availability requires normal metadata and no stopped input; a projected
Stopped input can keep normal metadata while preventing construction and result.
Whenever construction edges exist, their operation owner must remain registered,
even for a projection-only observation. This list invariant is stronger than the
coercion/output projection rule and is preserved.

An immutable record can fit multiple list contexts until a later input chooses one.
Those contextual projections now resolve through existing local-copy chains to the
record's original primary slot, keeping scalar gaps and more than two projections.
Ordinary typed lists retain their coercion-owned ports. Parameter and changed-narrowing
sources remain opaque; stopped-anchor seeds provide structural evidence only.
Streaming reuses the shared slot-use map and work limits, with atomic failures and
unchanged payload. No values, branch choice, lifetime authority or proof result is inferred.

Final contextual-list plans now retain the primary source shape captured before
expected-value conversion. Only actual primary projections retain a shape; ordinary
elements and whole-record conversions keep None. Producer registration, full replay,
report merging and qualification check source/kind agreement for every input,
including unobserved suffixes after a stop. Report copies charge four fixed units
per input before allocation; unused list capacity adds no input payload.

Observed scalar list projections can also link to an exact dispatch primary slot.
The immutable unnamed slot must match the source kind, width and signedness, and
the link retains the original element index. Conversion, construction and result
visits remain independent of projection and of dispatch initialization/result visits.
The list-specific construction-registration rule still applies to sparse reports.
Mutable reads, parameters, calls, reference loads and nonscalar source shapes remain
opaque. Inner element coercions retain their own ports. Required cases preserve
receiver/tail and list order across owners, scalar kinds, mutable snapshots, list
primaries, stopped-dispatch P006 and incompatible-width E207. Source conflicts,
initializer cycles, independent control and exact shared budgets are structural
evidence only.

Observed scalar contextual-list projections also follow eligible record receivers.
Each list-owned port retains its original element index and matches the source's
immutable unnamed slot zero against the captured kind, width and signedness. Source
results and receiver initialization remain required independently of consuming
receiver results and list projection/conversion/construction/result observations.
The list-specific operation-registration requirement remains in force whenever
construction edges exist, including projection-only reports.

Earlier projections survive stopped elements and bodies; every checked suffix
retains complete producer validation. Ordinary typed-element coercions keep their
own ports. Mutable sources, calls, parameters, reference loads and nonscalar primaries
remain opaque. Empty/multiple histories select no value. Missing evidence, stale
identities/layouts, duplicate visits, mixed cycles, independent control and exact
map/work bounds preserve atomic reports without new payload or loan/proof authority.
Required cases preserve nested/guarded receiver and list order, scalar kinds,
snapshots/shared loads, list-valued primaries, stopped-element P006 and width E207.

Composed emissions now link each observed initialized `Emission(EmitId)` port to
the original source block's primary slot zero or named field slot `index + 1`.
Whole-report qualification is shared with result-source indexing and preserves exact
statement, input, composition, target, alias, source-registry and edge identities.
Each composition resolves its input once through the existing qualified wrappers
and immutable local-copy chains, then validates the complete source record count and
ordered field names, including targets without an initialization observation.

Only initialization flags create these links. An emission-statement result does not
imply a target visit; a later stopped destination does not erase earlier initialized
targets. Source and destination layouts remain distinct, including partial expected
records and discarded destination fields. Empty records retain a primary slot;
direct Value emissions do not imply primary extraction. Unknown sources, reference
loads, parameters and calls remain opaque. Mutable or aggregate slot values retain
their existing Unknown candidates, and empty/multiple histories are unchanged.

Streaming shares the existing map and Flow limits without copying candidates or
charging report payload again. Corrupt suffixes and exact resource failures publish
no partial map. These identities do not select a value, establish runtime reachability,
grant lifetime authority or answer a proof query.

Composed emissions also accept qualified record-dispatch sources after ordinary
lookup. Tagged source/body identities and the complete count and ordered field layout
must agree before any target link is collected. Source publication remains independent
of receiver initialization, target visits and statement completion. Direct dispatch
expressions can retain mutable or aggregate slots as Unknown; local records containing
mutable fields retain their existing read-eligibility boundary.

Candidate-source collection and both graph qualifiers reuse this resolver and its
bounded source cache. They retain original Primary/Field positions and every
intermediate composition, including paths through multiple-candidate histories to an
Unknown slot. Missing links stay unresolved; stale owners, origins, slots, layouts
and mixed initializer cycles reject atomically. Shared map/cache/scratch/work limits
apply without copying new payload or selecting candidate values. Required cases
preserve receiver/composition/tail order, scalar/mutable/nested/empty records and
branches, stopped-destination P006 and duplicate-field E205. These source cases
remain separate from structural graph and resource-limit evidence.

Composed emissions also resolve through eligible record receivers. The shared body
lookup requires a qualified receiver hop before ordinary or dispatch source lookup,
then revalidates the complete source count and ordered field names, including targets
without initialization observations. Exact EmitIds keep primary slot zero and named
field index plus one. Original source publication and consuming receiver initialization
remain required independently of receiver results, target visits, statement results
and destination completion. Earlier initialized links survive stopped destinations.

Candidate collection and both forests reuse the same qualification and one source
cache entry per composition. They preserve intermediate projection/field chains and
empty/multiple/Unknown histories. Missing links stay unresolved after rebuilding;
stale links, layouts or receiver evidence reject atomically. Shared map/cache/scratch/
forest-storage/work limits add no payload or value/loan/proof authority. Direct Value
emissions, ineligible mutable/reference records, calls and parameters stay separate.
Required cases preserve nested receiver/composition/tail order, scalar and aggregate
values, mutable copies, empty records and branches, stopped-destination P006 and
duplicate-field E205.

The resolver reuses field, scalar/output/list primary and composed-emission slot
links, preserving their original ports and flags. Stored Normal edges do not establish
that a child returns; observed extraction stages and block results govern publication.
No entry-to-normal shortcut, type/candidate copy or value/ownership inference is
introduced. Failed capture or traversal publishes no partial metadata or links.

An internal bounded inventory now enumerates stored edges from all 31 families.
It preserves duplicates, exact ports, conditional routes and explicit backedges;
it neither fills gaps nor treats inventory order as execution order. Actual family
totals must match retained counters within the existing 262,144-edge limit. Shared
work is charged for families, stored rows (including empty rows) and copied edges.
Failed counts or budgets leave graph ledgers unchanged and return no inventory.
Successful compilation audits these counts after ordinary checks, pending-query
gates and documentation validation. A separate bounded pass resolves completed
point anchors, block identities, emission source/target links and restart sites.
Edges must stay within one function owner. Indexed output/projection/conversion/
address/reservation ports validate their selectors against retained producers;
snapshot and panic-prefix ports require matching producer kinds. Operation ports
must be declared by their owning producer, using one bounded registry that retains
call point identities separately from call IDs. These checks leave ledgers and
routes unchanged. Normal ports need no reachable incoming edge.
A bounded forward index now owns the validated inventory and maps exact source
ports to original entry positions. Each entry appears once in either a forward
list or a separate backedge list; duplicates and conditional routes remain intact.
Port-key ordering is structural, not execution order. The existing edge limit
also bounds source keys and index slots, with shared work charged before growth.
Failed construction returns no partial index and leaves stored ledgers unchanged.
Missing source keys, including ports seen only as destinations, mean no outgoing
edge was indexed; they prove neither termination nor independence.
A bounded structural walk follows only forward buckets from one exact seed port.
It retains visited ports and original inventory positions for encountered forward
edges and backedges. Duplicate edges remain distinct, while each port is queued
once, so converging paths and cycles without a Backedge marker cannot loop the walk.
Backedges are reported without following their targets; absent source buckets are
reported separately. A source with only backedges is a backedge boundary, not a
missing source. Both conditional paths are inspected, and Checked/Returned labels
remain uninterpreted. Visit order is not execution order or runtime reachability.
The edge limit bounds scanned positions, and inventory length + 1 bounds visited
and pending ports. Shared work is charged before growth, including empty walks;
failure returns no partial report and leaves the index reusable.
Successful compilation now collects independent reports for the exact HIR program
and function BlockEntry ports after existing gates. The collection retains one
validated index alongside reports keyed by owner, so edge positions remain
resolvable. Program owner 0 and each function's assigned owner are checked against
retained block metadata; duplicate, missing or mismatched identities are rejected.
Unused and recursive functions are inspected independently of call reachability;
calls do not traverse callee bodies. HIR function ordering does not assign owners.
The collection admits at most 65,536 entries and 917,504 retained report items
(visited ports, forward/backedge positions and missing-source boundaries). Each
walk checks the remaining item allowance before growth. Entry selection, index
construction and walks share the work ledger, including empty programs. Failure
returns no partial collection and preserves stored graph metadata.
The validated operation-owner registry now stays with the index. A separate effect
map describes Operation ports and observed output stages from the entry walks,
keyed by exact producer point and paired with its owner. Direct Bind/Write effects preserve the local ID,
canonical storage ID, optional RHS root and captured control mark. Reference-cell
writes remain distinct from pointee writes, and emitted-slot aliases retain their
canonical storage. Missing RHS metadata remains unknown; it is not synthesized.
Local-read effects now preserve exact local/canonical storage IDs and the producer's
normal/control flags. Reports retain the transferred program's local count after
bounded validation of read storage and stable alias roots; they do not copy local
types or values. Effect capture validates that bound, the operation-owner registry,
checked point/span, canonical mapping and original read-edge shape. Repeated ports
produce one record; failed identity or work checks return no partial collection.
A reference-cell read describes the cell, not its pointee. Never reads lack normal
completion; stopped predecessors keep later read effects absent. Required-only
inputs retain InputUse metadata without runtime read records. These structural
facts grant no copy/borrow authority or complete value provenance.
Explicit dereferences now retain a separate Deref effect with the exact pointer
root, shared/exclusive mode and captured normal/control flags. Capture validates
the completed producer and pointer points, parent/block/owner agreement, source
span, operation registry and original pointer/load/result edges. A stopped pointer
has no load effect; a shared `never` referent has a load without normal completion.
Reference-valued referents remain distinct from reads of their pointer cells.
Repeated visits produce one record, and shared work/effect limits are checked before
returning the collection. No aggregate type shape, pointee storage or value is copied
or inferred. Implicit field/list loads and reborrows retain their separate boundaries;
existing ownership/lifetime diagnostics and proof gates are unchanged.
Runtime field reads retain a Field effect with the exact receiver root, resolved
field index, implicit shared-load choice and captured normal/control flags. Separate
operation/result flags record independent Operation and Normal visits, including
sparse result-only reports. A checked normal flag never substitutes for a visit.
The producer's field count bounds the selected index after HIR transfer. Both stages
validate completed producer/receiver points, parent/block/owner agreement, source
span, operation registration and exact receiver/load/field/result edges. Result
visits require checked normal availability; Never fields can retain an operation
without a result. Shared-load Projection-only visits do not create Field reports.

Repeated visits merge flags into one fixed-size record; conflicts and shared
work/effect limits publish no partial collection and consume no variable payload.
Consumers revalidate the complete header and flags, and only observed field
operations can create slot links. A result-only report creates no operation link,
and field results remain terminal in the source resolver. Explicit dereferences
remain separate effects; reference-valued fields imply no additional pointee load.
Stopped predecessors keep later field stages outside the report. Required/static
fields and projected borrows keep their existing paths. These records describe the
raw field read before narrowing, without copying aggregate types or inferring
storage/value provenance, borrow authority, call termination or proof outcomes.
Indexed-read reports retain exact receiver/position roots, capacity, optional
initialized length, implicit-load/control flags and separate position/result
completion decisions. Load, snapshot and read observations are aggregated separately
at the producer point, so a stopped position can retain earlier loads/snapshots
without a terminal read. Stopped receivers retain no index effect. Capture validates
both completed roots, parent/block/owner agreement, source span, capacity/length,
stage selectors and exact load/snapshot/Checked/read/result edges. Only terminal
reads require a registered Operation owner. Repeated stages set their existing flags;
shared work/effect limits and conflicting metadata fail without partial publication.
The payload has fixed size and copies no type shapes or runtime values. Element
borrows, explicit dereferences and list-method stages remain separate. Encountered
read ports retain conditional bounds success; they do not prove bounds, runtime
reachability, precise storage, borrow authority or a proof result.
List/string size and list add now retain typed Method reports with exact receiver
roots, checked kinds, implicit-load/control flags and add item/length/capacity
metadata. Observed loads, snapshots and terminal operations remain independent:
stopped add items can retain earlier loads/snapshots, while stopped receivers produce
no method effect. Size operations have no add snapshot and string size has no
implicit list load. Capture validates complete roots, parent/block/owner agreement,
source span, kind-specific metadata and exact edges, including add's Checked capacity
route. Only terminal stages require registered Operation owners. Duplicate stages
set existing flags; conflicting metadata and shared work/effect limits publish no
partial collection. These fixed-size reports copy no types or values and do not
infer capacity success, storage, borrow authority, call termination or proof outcomes.
Existing receiver-first checking, argument/error precedence and add's new-list result
are preserved; add does not implicitly mutate its receiver. Explicit dereferences,
indexed reads and element borrows retain their separate operations.
Unary reports retain exact operand roots, checked operator kinds, compact scalar
types/widths and primary/control flags before outer coercion. Compatible boolean,
integer and floating descriptors are selected without copying or walking aggregate
types; malformed types and unsupported widths are rejected. Projection, operation
and result observations remain independent. Integer negation retains its Checked
result edge, so an operation observation does not imply a result observation or
successful arithmetic. Capture validates completed roots, parent/block/owner
agreement, source span, exact edges and registered operation/result owners.
Repeated stages update existing flags; conflicting metadata and shared work/effect
limits return no partial collection. Required construction can retain unary metadata
outside runtime entry walks; those points produce no runtime effect. Stopped operands
and signed-literal leaves keep their separate paths, and expected primary projections
are not repeated. These structural reports evaluate no values or proof outcomes.
Binary metadata retains compact Never/scalar/record/list/reference/union/other
classes without copying aggregate shapes. Record field counts, list capacities,
reference modes and union member counts come from the checked types. Shared scalar
references additionally retain exact referent kinds, widths and signedness; other
referents remain mode-only categories. Counts have
explicit bounds; unsupported nominal types stay Other. Reports preserve exact roots,
canonical operator symbols, type widths, primary/normal plans and control flags.
Ordinary checking establishes complete type compatibility and recursive equality
eligibility before capturing an equality flag. Matching categories or counts alone
never admit an operator. The flag records eligibility, not a comparison result;
it is distinct from integer arithmetic's checked-success requirement.

Capture validates bounded categories, operator/type domains, completed points,
parent/block/owner agreement, spans and both edge ledgers: the binary edges retain projections and
operation/results, while the sequence retains the exact left-to-right link and
ordered operand IDs. Checked integer results cannot bypass their success edge.
Left/right projection, operation and result observations remain independent; a
projected Never can retain its projection while stopping later stages. Operation
and result observations require registered owners. Duplicate observations update
existing flags, and shared work/effect limits or metadata conflicts publish no
partial collection. Supported record/list/shared-reference/union equality now has
these reports. Each binary record has fixed-size metadata, with no variable payload
charge or type traversal; operand producers retain their own shared payload costs.
Other classes retain Unknown effects. Exclusive-reference comparisons keep their
existing ownership-pass gate and Unknown boundary. Short-circuit and required-only
paths remain separate. No values, addresses, dereference authority, reachability,
arithmetic success or proof outcomes are inferred.
Scalar-leaf reports retain compact Null/Bool/Int/Float/String kinds, numeric widths,
control flags and independent construction/result observations. Capture checks
complete expression roots, owner/span identity, supported widths, exact construction/
result edges and registered operation owners. Duplicate observations update existing
flags; conflicting metadata and shared work/effect limits publish no partial
collection. Signed literals retain their direct roots before outer coercion, and
resolved static constants gain leaf reports at runtime uses. Static alias declarations,
ordinary storage reads, required evaluation and formatting text retain their separate
paths. Stopped successors gain no observations. Fixed null/boolean/integer values are
validated against their kinds and ranges; float/text payloads remain opaque. Qualified
result reports can supply singleton seeds, without establishing reachability or proof outcomes.
Static heap reports retain the nominal Allocator type, control flags and independent
handle/result observations. Capture validates completed expression roots, owner/span
identity, both exact edges and registered operation owners. Duplicate visits merge
flags; conflicting metadata and shared work/effect limits publish no partial
collection. Module aliases preserve their resolved identities, while ordinary handle
copies remain storage reads. Reports retain the original leaf before conversions,
call arguments and temporary consumers; required evaluation, hints and stopped
successors add no observations. A static handle report describes availability only;
it does not allocate storage, extend a lifetime or grant borrow/proof authority.
Existing nominal, lifetime, conflict, member and equality diagnostics remain unchanged.
Narrowing reports retain exact raw-source roots, changed/normal/control flags and
independent conversion/result observations. Capture validates complete expression
points, matching spans, parent/block/owner agreement and exact original edges.
Unchanged values retain only a forwarding result, without an invented operation or
operation-owner requirement. Actual conversions require registered operation owners;
conversion to Never may retain its operation without a result, while direct Never
sources retain neither observation. Duplicate visits merge flags, and conflicting
metadata or shared work/effect limits publish no partial collection. Required reads,
projected borrows and outer expected conversions remain separate. These records
replay no receiver effects, copy no types and infer no narrowed value, same-value
identity, successful execution or proof outcome. Mutable guards, invalidation,
ascription and borrow diagnostics retain their ordinary checking rules.
Coercion reports retain exact raw roots, pre-conversion primary source shapes,
Forward/Convert/Stopped decisions, primary/control flags and independent
projection/conversion/result observations.
Capture validates completed roots, matching spans, parent/block/owner agreement,
supported expression/short-circuit source kinds, selectors and exact original edges.
Forwarding adds no operation; direct stops add no observations, while a projected
Never can retain its projection without a conversion or result. Only conversion
operation/result visits require registered operation owners; projections remain
independent. Duplicate visits merge flags, and conflicts or shared work/effect limits
publish no partial collection. Composed fallbacks and expected contexts preserve
inner call/branch identities. Shared reborrows, unchanged shared forwarding,
required evaluation and uncaptured helpers remain separate. No target types or
values are copied, and these flags infer no transfer, borrow authority or proof outcome.
Predicate/ascription reports retain exact operand roots, checked operation kinds,
actual ascription changed decisions, normal/control flags and independent
operation/result observations, including erased no-op ascriptions. Capture validates
complete expression points, root spans,
parent/block/owner agreement, supported operand kinds, exact original edges and
registered operation owners. Operand spans remain distinct from the complete suffix
expression. Stopped operands gain no observations; a stopped predecessor excludes
later operations from the same entry walk.
Duplicate visits merge flags; conflicting metadata or shared work/effect limits
publish no partial collection. Computed target reads, required evaluation, type
queries and pending proof descriptors remain separate from runtime inputs. Reports
copy no target types or values and infer no predicate truth, refined value, borrow
authority or proof outcome. Operand/target error precedence and E208 remain unchanged.
Ordinary place-borrow reports retain the exact local/field path, canonical storage,
checked shared/scalar-exclusive mode and control flag. Independent flags record each
root/field-address visit, reference acquisition and result visit. An address visit
alone records neither acquisition nor result. Retained per-field record counts
validate indices after locals move into the checked program, without copying type
shapes. Capture checks completed point/owner/span identities, parent/block agreement,
local bounds, canonical alias storage, selectors, registered operation ownership and
the exact address/acquisition/result edges. Paths have at most 256 fields; copied
indices and address flags share the payload budget described below. Repeated visits
merge flags without another copy; conflicts or exhausted limits publish no partial
collection. Stopped predecessors exclude later borrows from that entry walk.
Reference-cell storage remains distinct from pointee storage. Indexed borrows,
reborrows, projected references and temporary borrows retain separate producers;
shared indexing can still report its ordinary root borrow. Observations grant no
new loan authority, longer lifetime, referent value or proof outcome.
Standalone temporary-borrow reports retain exact initializer roots, cell local/
statement identities, control and independent acquisition/result observations.
Validation checks completed point/owner/span identities, initializer parent/block/
site agreement, local bounds, temporary registration and the completed owning
statement's root. Original initializer/acquisition/result edges and registered
operation owners must agree. Stopped initializers have no cell or observation;
stopped predecessors exclude later temporary borrows from the same entry walk.
Records have fixed size and copy no initializer values or type shapes. Repeated
visits merge flags; conflicting metadata or shared work/effect exhaustion publishes
no partial collection. Reference-valued initializers retain their distinct cell
identity. Projected/indexed temporary materialization and reborrows stay separate.
These observations preserve full-statement lifetimes and grant no longer lifetime,
pointee identity, loan authority or proof outcome.
Reborrow reports retain exact parent roots, existing ReborrowIds, checked parent/
result modes, control and independent acquisition/result observations. Explicit
shared/scalar-exclusive reborrows and implicit exclusive-to-shared conversions use
the same producer. Validation checks completed point/parent/owner/block/span
identities, mode compatibility, site bounds, registered operation ownership and
original evaluation/acquisition/result edges. Site IDs remain unchanged when
other producers allocate intervening sites; parent calls retain their return
conditions. Stopped parents have no site or observations, while a shared Never
referent can be reborrowed without loading it. Records have fixed size and copy
no referent shapes or values. Duplicate visits merge flags; conflicts or shared
work/effect exhaustion publish no partial collection. Unchanged shared forwarding,
indexed/projected borrows and temporary materialization stay separate. These
observations describe child-loan creation without granting authority, extending
lifetimes or evaluating proofs; ordinary move/conflict/permission errors remain intact.
Shared element-borrow reports retain exact parent/index roots, source kinds, existing
sites, capacity/optional initialized length, control and independent address,
acquisition and result observations. Owned sources preserve bounded field indices,
field counts and canonical storage after locals transfer; temporary sources retain
their existing local/statement registration, while view storage stays opaque.
Validation checks completed point/owner/parent/block/span identities, source bounds,
temporary statement roots, selectors and exact original edges. Completing accesses
require registered operation ownership; partial addresses validate without a terminal
operation. A stopped parent produces no observation. A stopped index can retain the
earlier address without acquisition or result. The Checked bounds condition remains
explicit and does not establish success. Owned path copies share the payload budget
below; views and temporaries copy only fixed-size metadata. Duplicate visits reuse
records; conflicts and exhausted work/effect/payload limits publish no partial
collection. These observations grant no new loan authority, source value, longer
lifetime or proof outcome. Exclusive indexed paths and projected borrows remain separate.
Exclusive indexed-borrow reports retain the exact source place/canonical storage,
ordered field/index steps, bounded field counts and each index's original length
input and checked completion. These facts are captured while types and HIR remain
available, without extending the generic PathStep representation or copying types.
Independent flags record root/field addresses, per-index reservations, final
acquisition and result visits. Validation checks point/owner/parent/block/span
identity, source and capacity bounds, distinct index roots, exact ledger edges,
selectors and operation registration. Reservations precede index evaluation and
Checked edges retain bounds conditions. A stopped index excludes later visits and
terminal results; later disconnected ledger entries remain intact. Observations
infer no runtime reachability or bounds success. Prefix plus path length is capped
at 256; copied metadata and flags share the payload allowance below. Duplicates
reuse records, and identity conflicts or exhausted shared budgets publish no partial
collection. Ordinary field permissions, reservation conflicts, moves, lifetimes
and capability gates remain authoritative; reports grant no new loan authority or
proof outcome. Projected references retain their separate producer.

Projected-borrow reports retain exact parent roots, ordered materialization/field/
load/address steps, existing reborrow sites, parent modes and control. The stored
mode describes the final parent reference; the resulting borrow remains shared.
Field/address counts are captured while concrete types are available. Temporary
steps retain their original local/statement identities after locals transfer.
Independent flags record each projection and owned-field narrowing conversion,
final acquisition and result. Validation checks completed point/owner/parent/block/
span identities, temporary registration and statement roots, field bounds, step
order, selectors, operation registration and exact original edges. Narrowing after
a reference load remains forbidden. Stopped parents retain no site or observation;
stopped predecessors exclude later borrows from the same entry walk. Calls retain
their original conditional return boundaries. Paths contain at most 256 steps;
each copied descriptor and its two observation flags consume three shared payload
entries. Duplicate visits merge flags without another copy; conflicts and exhausted
work/effect/payload budgets publish no partial collection. Ordinary places, elements,
exclusive indexed paths and direct/implicit reborrows remain separate. These records
copy no values or type shapes and infer no pointee storage, narrowed truth, loan
authority, longer lifetime, runtime reachability or proof outcome.

Owned field/index writes now retain a Path effect with local/canonical storage,
ordered Field/Index steps, exact index roots/capacities/spans, RHS and control.
Paths reuse captured metadata without evaluating indices or replaying address/RHS
effects. Each copied path is bounded by 256 steps. Path steps, field indices and
address flags for ordinary borrows, field indices and counts for element borrows,
exclusive prefix/step/count/access metadata and stage flags, direct-call argument
roots, projected-borrow steps and observation flags, and observed output-part records
share a limit of 262,144 copied entries.
Lookup and copy work are charged before allocation;
duplicate operation ports copy a path once. Empty paths and owner mismatches are
rejected. Aliases retain their shared canonical storage and distinct local IDs.
Stopped address or RHS evaluation leaves the write outside the effect map when
its Operation port is not encountered. Index values and bounds success remain
unknown; the metadata does not establish precise overwrite or alias independence.
Indirect effects now preserve captured target/RHS point IDs, control and pre-RHS
origin snapshots. Roots remain canonical pointee owners rather than reference-cell
IDs or precise field/index locations. Later RHS retargeting does not change an
earlier snapshot. Incomplete and empty origin sets retain their completeness flag;
they do not establish precise writes or independence. Each snapshot is capped at
256 roots and the collection at 262,144 copied roots, separately from the shared
path/argument/output allowance. Copy work is charged before allocation, including
empty snapshots, and
duplicate operation ports copy origins once. Owner mismatches and exhausted budgets
return no partial collection and preserve reports and conservative marks.
Direct calls retain a Call effect with exact call/callee IDs, ordered argument
roots, captured control, the declared return boundary and independent operation/result
observations. A bounded lookup maps points to registered CallIds. Qualification validates
the independently registered callee entry/body and checked argument owners/parents, plus the original
argument-order and conditional Returned edges. Function HIR need not remain in the
checker. Callee effects stay opaque; capture never traverses bodies or changes edges.
Argument copies obey per-call and shared payload bounds and are charged once for
repeated operation or result ports. Result-only reports do not imply an operation visit;
empty reports, mismatched headers and Normal visits for declared Never calls are rejected.
Every retained report is revalidated before call-graph use, and only operation
observations create graph sites. Capacity, payload and work failures leave existing
reports unchanged, including failures after earlier calls were collected.
Stopped argument evaluation excludes the call and later arguments from the caller's
report when the declared argument boundary has no normal successor. A function with
a returning signature can still panic: its conditional Normal edge can be visited
structurally even when its body never returns at runtime. Unused/recursive bodies
retain independent entry reports. Neither return metadata nor observed stages prove
runtime completion, termination, values, loan authority or proof outcomes. Call result
sources and callee summaries remain separate.
Each invocation and Call report also retains a bounded shallow result shape from its
checked signature, including inferred local function results. Capture precedes outer
coercion. Scalar result shapes retain the kind, width and signedness, including the
non-null member of a nullable boolean or integer. Other shapes retain shared-scalar
referents, reference category, record field count, list capacity, union member count
or an opaque Other category. Runtime values, field contents and list lengths remain
unknown. This fixed-size header survives transfer of function HIR without copying a
type tree or reading the callee body's completion/layout.

Shape validity and `may_return` agreement are checked before invocation publication and
at call indexing, stage qualification, aggregation and graph validation. Stage and
retained-report shapes must match the captured descriptor. Invalid widths/counts/Never
agreement reject even for unobserved calls; stale partial reports reject atomically.
Work is charged before validation and publication. Shape copies use the fixed header,
and argument payload copies still occur once across duplicate observations. A returning
signature retains its shape when its body panics, while declared Never has no result
observation. Full-domain fact transfer, call-result provenance, callee summaries and
proof outcomes remain separate.
Entry reports now retain function-signature context from transferred checked HIR. Each
original FunctionId maps to its independent body, ordered parameter LocalIds, shallow
input shapes and result shape. A reverse index maps each parameter to its function and position. Empty,
unused, nested and recursive functions remain present; HIR vector order does not assign
owners. Supported typed export aliases keep exact signatures. Local annotated identity
bindings retain their existing B001 capability gate.

Signature construction qualifies root/entry/body identities, local bounds and registered
parameters directly, using its retained maps for global uniqueness. No temporary owner
or parameter set is built. Header count is capped at 65,535 and each parameter list at
65,536 before copying. Ordered IDs, input shapes and reverse-index records
charge three retained payload records per parameter against the shared 262,144 allowance
before operation effects are collected. Duplicate call visits copy argument payloads
once. No parameter type tree is copied. Retained-context validation checks header/body
and reverse-position consistency, including unused parameters; missing, extra, foreign,
reordered or oversized metadata rejects atomically under charged work limits.
Initializer rebuilds borrow this context without reserving parameter payload again;
shared-record initializers still charge their own retained descriptors. Source/header
agreement and full retained validation share Flow work, including exact-bound failures.

Function checking separately captures each parameter's original LocalId, FunctionId,
position and shallow Shape after checking its body and before transferring HIR. One
bounded source map retains the descriptors when the checker relinquishes its local-type
table. A complete parameter batch validates and charges work before publication;
duplicate, missing or foreign identities and exhausted source-map/work limits leave
previous captures unchanged. No recursive type tree is copied or type expression replayed.

Header construction checks shapes against both these captures and checked HIR local
types. Retained header and call access validate exact descriptor length, source identity,
position, shape validity and captured shape equality, including unused/stopped parameters.
Program-based initializer access also rechecks HIR type agreement. Empty functions and
empty programs still check captured-map bounds and cardinality; an empty iteration cannot
hide extra source metadata. Signature payload is reserved once, and initializer/per-call
views keep borrowing it without another descriptor allocation.

Shapes retain supported scalar kind/width/signedness, shared scalar referent kind,
top-level reference mode, record field count, list capacity and union member count.
Unsupported shallow forms remain Other. Aggregate interiors and exclusive referent
types remain opaque: equal counts do not establish equal layouts or reference-free
storage. Declared shapes remain independent of caller values and source observations;
stopped arguments retain their declarations without acquiring Normal observations.
The existing LocalId/PointId pair and per-call forest APIs are unchanged. No new
initializer eligibility, alias/mutation facts, loan authority or proof outcomes follow.

Every captured call must agree with its header's arity and result shape, including calls
after a Never boundary. Individual observations and graph reports revalidate callee
headers; result-only reports remain independent of operation sites. Ordinary argument
typing, coercion and borrow rules keep their existing checks. This context transfers no
argument values or origins between owners and grants no loan authority or proof outcome.

Call qualification exposes a borrowed positional association between each callee parameter
LocalId and its original caller argument PointId. It validates the entire call/header
relationship before returning the iterator, including exact arity, reverse positions,
registered independent caller/callee bodies and caller-owned argument roots. Grouped and
coerced arguments keep their
outer roots. Zero and unused parameters, typed exports, recursion and reordered HIR keep
their original identities. The view adds no retained payload or argument copy; its
bounded traversal charges `argument count + 1` shared work units before exposure.
Call-stage counts and report argument comparisons consume the view. Missing/stopped
observations remain independent: an association can describe an unobserved argument,
and a result-only report does not create an operation visit. Stale identities and exact
work exhaustion reject without publishing a partial view or changing reports/edges.
The association supplies no parameter values, callee summaries or new initializer links.

Entry reports also retain sparse argument observations by original PointId. Each row keeps
its CallId, parameter position/LocalId, caller owner and independent Entry/Normal flags.
One bounded lookup qualifies all captured arguments; each entry walk is scanned once,
and duplicate ports merge without another row or payload charge. Unobserved roots are
omitted. Empty argument sets need no walk scan. Stopped prefixes remain recorded even
when the outer call has no effect/site, while call Operation/Result visits do not create
argument observations. Wrapped roots and declared-return boundaries stay unchanged.

The temporary lookup is capped at 262,144 arguments across calls, with the existing
65,536 per-call bound. Total scanned walk ports are capped at 917,504. Each retained
argument row reserves one unit from the remaining shared payload after existing analysis;
parameter headers and call argument vectors keep their existing reservations. Work is
charged before lookup construction, scanning and publication. Stale owner/root/parameter
identities and exhausted limits reject atomically, preserving reports and edges. A Normal
flag records a visited port, not runtime completion, argument values or loan authority;
returning signatures retain their structural observations even when their bodies panic.

Before argument source lookup, retained rows are revalidated against bounded call and
port reconstruction. CallId, position, parameter, root and caller owner must agree.
Missing rows and omitted Entry/Normal flags remain conservative; retained flags cannot
exceed actual observations, and a row with neither flag rejects. Revalidation uses charged
scratch work without reserving retained argument payload again.

Normally observed arguments receive the existing Direct descriptor at their original
root and caller owner. Field, scalar-block and scalar-dispatch sources reuse the existing
qualifiers through groups, non-projecting Forward coercions, unchanged ascriptions and
eligible immutable locals. Opaque inputs retain an explicit unknown descriptor; missing
or Entry-only argument observations produce no source row. Source evidence remains
independent of argument observations, so missing field evidence removes only that link.
Earlier argument sources survive a stopped later input without requiring a Call effect.

One bounded Lookup cache is shared across argument rows. Repeated reads of the same
eligible field source reuse its checked descriptor and source forest. Each output row
reserves one shared payload unit in addition to existing cache charges; row, payload,
hop and work limits remain checked. Stale argument or producer metadata and exhausted
limits publish no partial source report. This adds no parameter values, cross-owner
origins, initializer eligibility, callee summaries, loan authority or proof outcomes.

Stored argument sources have a bounded borrowed view. It revalidates retained argument
rows, then requires exactly one descriptor for every retained Normal row, including
explicit unknowns. Caller owner, original point and the full Direct descriptor must
match fresh source qualification. Missing, extra, stale or mixed descriptors reject
before exposure. Conservative omitted rows/flags require matching omitted source keys;
omitted field-result or block-consumer links require matching unknown descriptors.

The view shares one Lookup cache and charges its work and cache storage before
publication. It copies no argument vectors or source rows and reserves no additional
row payload. Entry reports validate the view before returning, charging scratch cache
storage against remaining shared parts. Oversized maps reject before reconstruction;
exact work/payload exhaustion leaves reports and edges unchanged.

Entry reports now retain a separate argument source forest. Nonempty source maps first
qualify both the argument-source view and the expanded candidate/direct graph under one
remaining work/payload budget. Empty source maps still validate argument-row agreement;
a missing map cannot hide normally observed arguments. No argument vectors or intermediate
root list are copied.

Each `Visit::Argument(owner, Direct)` retains its original argument PointId and descriptor,
including explicit unknowns. Known field/block/dispatch slots enter the existing iterative
walker. One shared/cycle state spans all arguments, so repeated source slots share their
history without merging argument identities. Unknown, empty and multiple candidate
histories stay distinct; no candidate value is selected. Candidate keys remain
`(block, slot, position)`, separate from argument PointIds. Deterministic map iteration
is structural inventory order, not an execution-order or runtime-completion claim.

Argument visits, source visits, seen roots and pending frames share bounded storage;
each unknown argument still reserves a visit. Qualification caches and traversal consume
the same remaining budget. Oversized maps, late identity/owner faults and exact work or
peak-storage exhaustion reject without publishing a partial forest or changing prior
reports/edges. Sparse argument and source observations remain independent of Call stages,
including reached prefixes of stopped calls. This is structural evidence; source
behavior, parameter values/origins, loan authority and proof outcomes are unchanged.

Per-call access first validates the complete retained argument walk against bounded
reconstruction. Missing, extra, reordered or stale argument/source visits reject before
exposure. A bounded marker-position index retains one entry per normally observed
argument. The context borrows the original report and complete walk; Shared references
to history under earlier arguments or calls remain available. An isolated slice is not
a complete source history.

Each call exposes its canonical invocation and an exact-size borrowed iterator in
parameter order. Entries keep the parameter LocalId, original caller PointId, optional
argument observation and optional marker position. Missing rows, Entry-only rows,
normal unknown sources and normal known sources remain distinct. Call/header and every
selected association are checked before returning; caller and parameter owners stay
separate. Conservative row/source omissions remain independent of Call effects.

Complete-walk comparison/scanning, reconstruction storage and marker-index payload are
charged before publication. Iterator validation and lookup work are prepaid even if the
iterator is not consumed. Entry publication qualifies one context and reuses it across
all captured calls, without copying argument vectors or reserving per-call payload.
Oversized walks/argument lists, late identity faults and exact work/map/payload exhaustion
reject atomically. Function facts still start from declared parameter domains; call
results keep their full declared domain without inspecting callee bodies. These
associations grant no value specialization, origin transfer, mutation authority or proof
outcomes. Declared parameter descriptors are retained and validated; conservative call
invalidation remains separate.

Call-input characterization identifies the borrow pass's per-argument State as the
candidate capture boundary. It preserves guarded origins, bounds and component paths.
A reference cell and its referent have distinct paths; record fields use Slot(index + 1),
while storage projections use Field(index). Dependency root sets omit those paths, and
Unknown scalar-source histories do not prove absence of references or mutation.

Argument states must be retained when each argument finishes evaluation. A later
argument can reassign a reference cell while the earlier argument still holds its old
reference. Final dependency maps and binding facts therefore cannot reconstruct call
inputs. Existing Facts.calls records describe call results; null results can discard
all origins despite reference-bearing arguments. Stopped prefixes and argument Normal
observations remain independent of Call effects. Unused parameter origins still refer
to declared Input components rather than concrete caller storage.

The borrow pass now retains these states in Facts.call_inputs by CallId. Each snapshot
keeps its callee FunctionId, caller root body, declared argument count and existing call
entry guard. It owns the evaluated argument prefix, including a final stopped argument;
unvisited suffixes are absent. The normal count identifies the continuing prefix. This
count describes borrow evaluation and is independent of graph Normal/Operation visits.

Snapshots move the existing full States after call-contract checking, preserving origins,
bounds, active variants and present/proof guards. They do not clone HIR types, re-evaluate
arguments or replace abstract Input/Slot provenance with concrete locals. Nested calls
and unused function frames retain distinct sites and callers. Restart replay publishes
snapshots only from its converged pass and charges their function-fact merge work.

Each snapshot reserves one header record, one per evaluated argument and the existing
State weights in the shared borrow-fact budget. Allocation and publication are preceded
by bounded work/payload checks. Result states, return transfers and snapshots share one
final reservation; a snapshot failure cannot partially publish that call's maps. Exact
payload/work/body limits, invalid prefixes, later argument writes, stopping, guarded
union alternatives, alias slots, allocator bounds and restart convergence have structural
tests. Existing source contracts and capability pins remain unchanged.

Snapshot headers now embed CallId and each State carries its argument position. A bounded
borrowed HIR index traverses wrappers, nested blocks, conditions and indexed paths without
evaluating them. It checks CallId, callee, caller root, arity and declared result against
existing invocation/signature qualifiers, including calls not reached by borrow evaluation.
Original caller PointIds come from that checked CallId/position pair, never span matching.

The snapshot view validates embedded identities, evaluated-prefix shape, complete payload
weights and guard handles. It borrows Program, Reports and Facts; no arguments or States
are copied and borrow analysis is not repeated. Each per-call access revalidates live
invocation/signature identity before returning parameter LocalId, original caller PointId
and an optional borrowed State with its borrow-completion flag. Missing snapshots and
unvisited suffixes remain absent, independently of graph argument and Call observations.

Index records and snapshot payload share a bounded validation allowance; traversal depth,
pending items, map sizes and work are bounded before exposure. Late corruption or budget
failure returns no partial view and leaves source reports/edge counts unchanged. The
checker qualifies this view after borrow analysis and entry reports. Reordered states,
foreign sites, stale caller metadata, invalid guards, deep wrappers and exact limits
have structural regressions.

Declared access now uses full Program parameter types after signature validation.
The existing bounded type traversal checks the complete type before classification.
Primitive values and fully reference-free records, lists and unions classify as Value;
record primaries and every field/element/alternative are included. Direct shared scalar
references retain Shared(kind), and supported exclusive boolean/integer/float references
retain Exclusive(kind). Nested references, reference-bearing aggregates, opaque foundation
types and unsupported scalar kinds remain Unknown. Value describes only the parameter's
passed storage; it does not establish call purity or absence of other effects.

The snapshot context borrows Program and retains one bounded access record per declared
parameter, including unused parameters. These records share its validation allowance with
HIR calls and snapshot payload. Per-call mutation-input access recomputes the selected
declared classifications before returning parameter LocalId, original caller PointId,
access and the optional borrowed State/completion flag. Revalidation and iterator lookup
work are prepaid even when the iterator is not consumed. Stale/missing/extra records and
late budget failures expose no partial result and leave source reports unchanged.

Classification never specializes a declared union from a concrete argument. An exclusive
argument passed to a shared parameter retains the shared contract; stopped or unvisited
arguments retain their declared access without inventing State or Call observations.
Candidate scalar storage now reuses checked exclusive-place identities and retained scalar
referent kinds. Current Program locals, complete reference-free containing types, exact
field paths/counts and the selected field's write permission must agree. Immutable owned
containers can expose mutable fields. A bounded borrowed HIR block index supplies complete
alias target types; canonical root/view/emission identities and full backing types are
checked before an emitted slot qualifies. Discarded or opaque backing stays unknown.

The storage index shares witnesses for repeated places while preserving distinct alias
views. Each lookup revalidates its witness and exact source identity. Storage Field paths
remain separate from value-component Slot/Deref paths. Abstract inputs, expired/temporary
origins and indexed projections remain unknown; allocator bounds never become physical
loans. Unknown sources do not imply absence of mutation.

Per-call candidate metadata borrows original snapshots and origins, retaining parameter
LocalIds, caller PointIds, declared access, guards and stopped/unvisited arguments. Each
normally evaluated exclusive argument lists qualified origin/witness pairs and an explicit
unknown flag for absent, unsupported or incomplete guard coverage. Value/shared access
describes only that argument's storage. A normal argument does not establish that the
call ran; call-entry guards and evaluated-prefix counts remain independent.

Snapshot, block/storage index, call-row and candidate payload share one bounded allowance.
Late identity/work/payload failures publish no partial collection. Guarded alternatives,
later-argument retargeting, stale full layouts and missing-origin cases have structural
tests. No callee is specialized. The scheduled scalar consumer below applies qualified
direct-call invalidation; restart/E225 propagation and proof outcomes remain separate.

Qualified candidates now also carry guarded whole-owner fact roots. Ordinary locals map
to their own storage; emitted views map through the canonical alias root. Field paths and
lexical views remain in the original candidates, even when they share one fact root.
Repeated roots merge their source guards under the existing root-capacity and payload
limits. Mapping never consults final reference/cell maps or declaration snapshots.

Call transfer inputs retain the original calls and independently validated operation/result
observations. A transfer needs an observed Call operation and a complete evaluated argument
prefix. Its root guards combine call entry, argument presence/proof and source guards.
Missing operations, stopped prefixes and missing snapshots keep transfer knowledge absent;
result-only observations never create mutation transfers. Nonreturning calls can retain
operation inputs without a result observation.

Unknown input storage or argument guards that do not cover call entry retain an unknown
fallback under the full entry guard. An absent unknown guard means transfer knowledge is
missing; a false guard is a known inactive fallback. Neither claims purity of the callee.
All call reports, including orphan rows, are validated before publication. Late identity,
guard, root-capacity or work/payload failure returns no partial map.

Call transfers also retain entry-control authority: Independent, Dependent or Unknown.
Qualification uses the original invocation, observed operation, complete borrowed argument
snapshot and source-control ancestry. Result-only observations, stopped prefixes, missing
snapshots/transfer knowledge and incomplete ancestry stay Unknown. A known dependency
survives missing ancestor captures. Conditions do not inherit the later branch they compute,
and function owners remain separate. Source identity and entry guards are revalidated.

Entry classification does not qualify argument-presence or mutation-origin guards and
cannot establish that a call has no mutations. An independent entry may still have unknown
mutation targets. Dependent entries retain all candidates even when their raw entry/root
guards are false. No final refinement map or current checker control flag supplies history.
Each retained authority consumes an additional shared payload unit; ancestry work and late
failures stay bounded and atomic. These are structural records, not executable proof results.

Ordinary `bools`/`tags` refinements still use lexical place keys and their existing forgetting
rules. Proof-dependency marks remain monotone. These transfer inputs change neither fact
table. A separate scalar consumer now applies invalidation to immutable graph snapshots.

Direct scalar borrow addresses, acquisition and normal stages preserve scalar storage after
exact source/owner/type/edge qualification. They produce no scalar reference value facts.
Fields, emitted aliases, receivers, temporaries and other reference operations keep their
existing conservative boundaries.

The call projection retains every candidate root regardless of raw entry, argument or
origin guards. Exact exclusive targets require a direct scalar borrow, optionally reached
through already-qualified transparent groups/coercions/narrowing/ascriptions. Reference
variables, fields/aliases, unknown access and incomplete captures retain an unknown fallback.
An observed operation is required; result-only and stopped calls create no mutation input.

At the scheduled Call operation, the qualified input row must match the current state.
Known targets reset initialized cells to their declared domains and discard current
version/origin identity. Uninitialized, partial and unavailable cells keep their status;
control marks accumulate. Unaffected cells and old copied values remain unchanged. Signature
value/shared inputs introduce no caller mutation targets; this does not establish purity.
Even an empty callee body supplies no fact about whether an exclusive target changed.

Missing state, unknown targets or unsupported target metadata remain unavailable, and no
later call/write restores that state. Path, indirect and alias writes retain this fallback
before post-mutation facts are used; more precise alias support needs complete backing
layouts. Nonreturning calls can record operation state without inventing a normal result.
Conditional paths join conservatively. Late identity, shape and budget failures discard the
private candidate snapshot and publish no partial update. Call-result value facts remain
separate from these mutation effects.

The bounded scalar-domain representation now implements the
[profile 1 abstract values](../../docs/reference/stdlib/proof.md#abstract-values).
Integer sets retain at most 16 sorted distinct values; larger sets become interval hulls,
and intervals containing at most 16 integers enumerate. Joins preserve these rules.
Boolean subsets are nonempty, null has its own bit, and an absent non-null alternative
is represented separately. Bottom has neither values nor null. Unsupported shapes have
no domain representation, which is distinct from bottom. Supported unknown scalars use
their full declared domain, including signedness, width and nullable alternatives.

The test-only literal seed analysis borrows independently qualified scalar reports.
Its declared domain and result value stay separate: operation-only observations supply
no value, while supported result observations supply the captured singleton.
Replayed or stale literal payloads reject;
unused static metadata, ordinary reads and stopped successors gain no invented seeds.
Control marks remain attached to the original reports.

Parameter and result seeds borrow full Program types after signature qualification,
preserving FunctionId, LocalId and parameter positions even for unused frames. Actual
arguments and literal/panicking bodies never specialize these declarations. A declared
`never` result has the empty domain; this does not establish result availability.
Literal/declaration maps and domain payloads share one bounded allowance. Constructors
and joins charge work before allocating bounded values; late failures expose no partial
context.

Initial scalar versions retain the checked owner, LocalId and definition: a parameter
position or an observed ordinary immutable Bind PointId. Same-value origins are separate:
parameters use function/position identity, and literals use owner/producer PointId. Equal
domains do not merge origins. Each direct copy keeps the source domain and origin while
retaining its own destination storage version. Parameters always supply full declared
domains, including when all visible calls pass the same literal.

The legacy initializer-copy analysis is retained for regression comparison; production
entry preparation uses declarations directly and leaves current values to snapshot capture.
Direct integer/boolean/null producers qualify through explicit groups, observed unchanged
narrowing/ascription and non-projecting Forward wrappers. Immutable reads revalidate their
canonical storage, owner and initializer or parameter version. Source and destination scalar
kinds must match exactly. Copy chains resolve by dependency using bounded iterative traversal;
numeric LocalId order and source spans do not determine value identity or execution order.
Control flags accumulate through the chain. Ordinary refinements, mutable frontend caches
and proof-dependency marks are unchanged.

An unavailable copied value remains distinct from its declared domain and from bottom.
Missing inputs and observations do not prove uninitialized storage. Mutable reads, emitted
aliases, changed narrowing, nullable conversions, computed expressions, block/emission
selection and call results remain unavailable to this copy layer. Separate declared seeds
still retain supported nullable domains and bottom for `never`.

Seed, version, producer and copied-value payloads share one bounded allowance. Cycles,
stale versions, foreign owners and exhausted work or payload budgets expose no partial
context. These are initial immutable candidates, not per-program-point storage state.

A separate mutable-event context now qualifies observed Bind and Write operations using
the shared storage statement validator. It retains exact owner, local/canonical storage,
RHS child, statement/site ancestry and ordered edges. Whole-binding write permission is
required; mutable fields alone do not permit whole-owner replacement. Emitted aliases
also retain their local permission and canonical root/target/field identity.

Each event borrows its original report and the declared types of its local and canonical
storage IDs. Ordinary supported scalar storage receives a distinct Bind or Write candidate
version at its original PointId.
Its domain is the full declared domain, independent of the RHS value. Candidate versions
do not establish initialization, current-read values or same-value origins. Missing RHS
evidence remains unknown; unobserved operations and writes stopped by their RHS add no event.

Alias and opaque events remain recorded without a plain scalar version. An alias-local
type can differ from its canonical local's type, so both declarations stay available.
These declarations do not establish the completed backing-field layout needed for an alias
scalar transfer. Reference cells remain distinct from pointee storage. Call, Path and Indirect mutations
retain their separate report families; this event map cannot establish mutation absence.
Events and domains share the existing seed/copy budget, and late identity or budget failures
expose no partial context. Control/dependency marks, frontend caches and the immutable
initializer index remain unchanged.

The scalar state carrier distinguishes unavailable storage evidence, uninitialized storage,
partial initialization and initialized storage whose scalar facts may be unavailable. A
supported unknown value retains its full declared domain. FALSE reachability and initialized
empty domains canonicalize to bottom; uninitialized or missing cells never do. Bounded
snapshots share immutable balanced cell trees, preserving earlier values when another
version changes. Updates copy only the changed path; joins reuse identical subtrees.
Logical cell size and newly allocated nodes have separate bounded accounting. External
imports reserve their full reachable tree; sharing cannot hide unaccounted storage.

Guard restriction changes reachability only. Joins ignore bottom inputs, use canonical domain
joins and keep exact version and same-value origin metadata independently when all live inputs
agree. Equal domains cannot manufacture an origin. Missing live evidence stays unavailable;
partial initialization has no usable scalar value. Control flags join over live inputs.
No guard gains authority merely by entering this carrier, and proof-dependency marks remain
unchanged. Invalid guards, foreign identities or exhausted work/payload limits publish no
partial state; guard-engine exhaustion cannot be accepted as its fallback TRUE result.

Entry seeding is integrated at each original owner/BlockEntry pair, including unused frames.
Only parameters start initialized, using their full declared domains and parameter identities.
Future immutable Bind and qualified mutable scalar Bind cells start uninitialized. Prior copy
values and Write candidates cannot supply entry-time values; alias/opaque mutable storage
remains unavailable. Never parameters make the entry bottom, while a never result or panicking
body does not. Entry seeds and published states share the scalar allowance, including earlier
allocations cleared by bottom. Candidate values and mutable frontend caches do not specialize
these states. Entry declarations build the cell tree directly in LocalId order;
that order never substitutes for execution order. Every row remains subject to identity,
domain, duplicate/order and payload validation, including when an earlier parameter makes
the frame bottom. Shared snapshots validate closed roots before copying or discarding cells;
test-only mutable fixtures retain full cell and cache validation.
The existing 1000-matcher acceptance case fits the unchanged work limit.

A bounded source-port graph now associates those entries with original owners, scopes and
source spans. It retains incoming edges from unreached source ports explicitly; those ports
have no scalar state and cannot supply initialization or bottom evidence. Edge identities,
routes and restart boundaries remain attached to the original graph. Predecessors are
ordered by source location, including their distinct operation and result stages.

The scalar schedule processes a reached port only after its reached forward predecessors.
Ready-port ties use source locations, independent of reachability-walk order and hash seeds.
Restart edges remain visible but do not enter the acyclic schedule; header resets are still
required before transferring facts. Cycles, orphan ports, mismatched frames and exhausted
work or payload allowances reject without publishing a partial context.

Parameter versions anchor at their declared function entries. Immutable and qualified mutable
Bind versions and Write versions anchor at their original operation ports; normal observations
are recorded independently. A result-only port cannot create a definition operation. Candidate
copy values and frontend caches cannot select a definition site or establish its current value.
Equal domains still do not invent a merged identity, and earlier entry snapshots are unchanged.

Forward adjacency and visited membership use bounded hash lookups; original edge vectors
retain traversal order. The explicit scalar schedule selects its own source order. These
checks share the existing internal work/payload limits, not a completed per-query logical ledger.
The original 1000-matcher acceptance case still fits those limits.

An immutable snapshot arena now retains entry snapshots and before/after views at every
scheduled port. Unchanged states share private handles; changed states and canonical joins
allocate new headers and changed tree paths. Publishing another port cannot replace an
earlier row or mutate its cells/domains.
Unvisited ports, reached ports with unavailable analysis input, and known bottom remain distinct.

Incoming states use completed predecessor outputs in source order. Every contribution is
validated, including when an earlier input is unavailable. Unreached predecessors and restart
edges leave the input unavailable; even a completed restart cannot provide header facts before
reset qualification. Branch routes alone supply no guard authority. Distinct known states use
the existing domain, initialization, version/origin and control-mark joins; identical handles
reuse the same immutable state without manufacturing identity from equal domains.

Capture forwards unchanged storage state through structural Entry, Normal and BlockEntry
ports, qualified scalar literals, ordinary scalar reads and unchanged ascription operations.
Qualified ordinary scalar Bind and Write operations now replace their destination cells
using independently observed RHS facts and their original declared domains.
Other operations and scope/result boundaries produce unavailable output until their
transfers are qualified. Known bottom remains bottom without applying a transfer.
Definition associations check original parameter/Bind/Write sites and independent normal
observations. Cached candidate values do not initialize a captured binding or specialize a
callee. Missing analysis input establishes no value, initialization or dependency-independence
proof. Existing dependency marks and ordinary checking remain unchanged.

Seed imports, newly allocated tree paths, joined states and both views of each port share
the existing payload/work limits. Historical shared nodes retain their original charge.
Partial schedules, stale owners/handles and late definition or resource failures expose no
partial context. Port membership uses hash lookups without choosing traversal order; the
original 1000-matcher acceptance case still fits unchanged limits. Snapshot inspection stays
test-only until production value/query consumers are qualified.

Bounded expression records now capture literal and current-read values at independently
observed Normal ports. Literal operation/result flags must match the reached graph and original
owner, scope, span, type and payload. Ordinary reads revalidate canonical storage, declarations
and actual result ports; checked read `normal` alone creates no result observation. Alias,
reference, receiver, temporary and opaque reads remain conservative.

Supported literals retain singleton domains and distinct producer origins. Reads borrow the
current before-state, validate its cell and completed definition version, check the domain
against the declared type and copy its domain, optional version/origin and control marks.
Parameters retain full declared domains regardless of call arguments. Candidate initializer
values never replace missing current-state evidence. Missing, uninitialized, partial and
unavailable cells supply no value; bottom stays distinct. Equal domains cannot create identity,
and copied result records remain unchanged after a later state changes.

Transparent groups, non-projecting Forward coercions, unchanged narrowing and unchanged
ascriptions now forward observed inner expression facts to their original outer PointIds.
Existing producer qualifiers validate exact owners, scopes, spans, kinds and inputs;
the reached graph must retain the expected predecessor edge and independent stages.
Groups, Forward coercions and unchanged narrowing have no operation stage. Ascription
operation/result observations remain independent, and a result cannot invent an operation.

Forwarding preserves the current storage snapshot and copies the domain, optional version,
same-value origin and accumulated control marks. It creates no new version or equality
identity. Missing inner facts or unavailable outer state remain unavailable, including
result-only paths with a missing operation predecessor. Earlier copied facts retain their
own domains and controls. Predicates, changed narrowing/ascriptions, wider conversions,
stopped operands and unsupported sources gain no scalar transfer. Primary-port histories
are described below.
Calls and storage updates through aliases, paths or indirect storage still stop
current-state propagation; earlier facts remain historical.

Non-projecting nullable conversions now retain exact source/target scalar descriptors
from the checked outer HIR coercion. A compatible boolean/integer can enter its nullable
type, and null can enter any supported nullable scalar type. Width and signedness remain
exact. Capture/replay, effect reports and graph qualification validate the original point,
owner, input, stages, control and type pair. Projected conversions use the saved
primary described below. Other unions and numeric/library conversions remain opaque.

Independent operation/result observations preserve storage only at reached qualified
operations. A result requires matching source/operation/result state and completion
histories before copying the saved domain, local/version association and same-value origin.
Value control accumulates without rewriting prior storage or completion histories. The
nullable target adds no possible null to the source value. Typed block emissions, copies
and call arguments consume the converted fact; calls retain their declared domains and
never inspect callee bodies.

Missing sources, unavailable state, unknown completion and incompatible source domains
produce no value. Known bottom requires a known bottom state; unobserved operations produce
no expression record. Exact work/payload limits and identity failures preserve prior records.
This extends internal scalar propagation; proof outcomes and transitive per-query E225
qualification remain incomplete.

Direct scalar primary Projection ports now retain separate bounded value histories.
Ordinary record scope/slot headers validate complete immutable null/boolean/integer
layouts. Qualified named-field initialization preserves the saved primary and current
scalar storage, including outer-scope emissions; it grants no field or alias value facts.
Mutable, reference-bearing and unsupported suffixes remain opaque.

Unary/binary/coercion projection qualification reuses original source-slot links and
producer stages, retaining exact owners, inputs, integer widths and explicit groups.
Publication validates the source, completed block and projection rows before copying the
saved emitted domain and origin. Later tail writes cannot replace that value, and no local
storage version is attached. Whole-record values and operation results have their own
histories. Both binary steps are independent. A reached left projection can retain a
value when the right operand stops.

Missing/ambiguous slots, incompatible domains, unknown completion/control and unsupported
histories remain unavailable. A wholly nonreturning entry retains its existing unknown
control boundary. Known bottom and skipped, unobserved projections remain distinct.
Shared work/payload limits and stale or duplicate publication preserve prior records.
Immutable stored records, projected Forward results and eligible dispatch results
reuse these primary histories. Structural tests cover the transfers. Broader
layouts, arithmetic, restarts and executable proof queries remain open.

Immutable record bindings now retain exact primary descriptors alongside scalar Bind
descriptors. Original initializer/source links, canonical storage, owners and complete
immutable null/boolean/integer layouts are validated before admission. Completed record
primaries occupy a separate fact map; whole-record reads never become scalar expression
facts. Groups, Forward wrappers and unchanged ascriptions preserve the record identity.

Record Bind transfer saves the primary domain and origin in the existing versioned local
cell. Each copy has its own destination version while retaining its saved value origin.
Unknown record values have no declared-primary fallback, and missing facts or state do
not restore storage. Later writes to the original scalar source cannot change the record's
saved primary. Mutable, parameter, reference-bearing and unsupported records stay opaque.

Record reads validate their original definition, canonical local, operation/result rows,
current version and control before publishing a separate record fact. Stored Projection
ports consume those facts without reopening the source block's old state. Projection drops
the record local/version association and retains the saved domain, origin and accumulated
control. Whole-record equality gains no primary projection. Unknown current histories,
ambiguous cells, incompatible values and missing operation/definition evidence remain
unavailable; known bottom remains distinct from unobserved execution.

Record observation, storage, read and projection publication share existing work/payload
limits. Failed identity checks, short budgets and duplicate publication preserve prior
records. Empty-map fast paths retain record-free analysis costs; the original 1000-matcher
case passes without budget changes. This is internal structural evidence.

Projected Forward coercions now publish saved scalar Projection facts at their original
result ports. Qualification requires the original projection/result edge, checked producer,
owner, complete eligible record layout and independently observed stages. Result snapshots
must retain the projection's state and completion control. Domains must fit the declared
primary type; result facts copy saved origins and accumulate control without carrying
record/local versions or changing earlier histories. Typed bindings, scalar copies and
call arguments consume these facts; call results keep their declared domains.

Missing projections, unavailable storage, unknown completion and incompatible domains
remain unavailable. Known bottom stays distinct from unobserved/stopped execution.
Sparse stages, stale owners/edges/histories, duplicate publication and exact work/payload
limits have structural regressions.

Projected nullable conversions retain the exact checked primary and target types.
A null primary can enter any supported nullable scalar type. Boolean and integer
primaries can enter their own nullable type, preserving integer width and signedness.
The graph checks the original Projection → Operation → Normal edges independently.
When the projection qualifies, each observed downstream stage keeps its own history.

Result publication requires matching owners, types, storage and completion histories.
It reads the saved primary, preserves its domain and origin, and combines value,
operation and completion control. A later write to the original local cannot change
the saved value. A non-null primary stays non-null after conversion. Missing histories
leave the value unavailable, and stale identities fail before publication.
Wider unions, arithmetic, restarts and executable proof queries still need separate
qualification.

A dispatch with a null, boolean, supported integer, nullable boolean or nullable
integer receiver can publish the body's emitted scalar or nullable scalar
directly. It can also publish a record's primary when every result slot has
an immutable, supported scalar layout.
The result comes from the body's completed slot and can differ from the receiver.

Inside that dispatch, `$` reads the value and origin saved at receiver initialization.
The read checks its current storage and control history as well as the saved
input. A write to the source local leaves the saved domain and origin intact.
Each nested dispatch has its own receiver. Whole-record copies and scalar or
nullable conversions preserve the primary, including writes after emission.
The required source case checks that the receiver runs once and that both
conversions print the saved value. [Saved dispatch primary](../../docs/conformance/sources/dispatch_saved_primary.mwy)

A normally completed empty body contributes null at its own dispatch point.
When a guard can either emit or omit the primary, a nullable result includes
both alternatives. If the body stops, earlier receiver reads retain their saved
values. A missing storage or completion history leaves the result unavailable.
The direct-result case checks nested receivers, writes before and after emission,
an independent boolean result and an empty body.
[Primitive dispatch results](../../docs/conformance/sources/dispatch_scalar_result.mwy)

For nullable receivers, the checked binding supplies the exact boolean or
integer member type. At each `$` read the analysis can retain a known null,
the non-null values, or their union across paths. An input that stops before
initialization supplies no receiver. A direct dispatch that stops its enclosing
function or program can still supply a saved value to a read before the panic.
[Nullable receiver across writes](../../docs/conformance/sources/dispatch_nullable_receiver.mwy) ·
[Saved read before panic](../../docs/conformance/sources/dispatch_nullable_receiver_stop.mwy)

The scalar analysis qualifies an immutable record receiver when its producer
and checked receiver type have the same complete layout. Every slot must be
immutable and hold null, a boolean or a supported integer. Qualification checks
field order, names and exact scalar types, including fields the dispatch never reads.
The receiver can come from a record block, an immutable copy or a qualified
dispatch result.

At each reached `$` read, the analysis retrieves the record primary saved at
receiver initialization. Nested dispatches resolve their own receiver. A write
to the original local leaves the saved domain and origin intact. A stopped body
can still have an earlier read with a known value. For a completed body, the
analysis publishes the emitted scalar, nullable scalar or eligible record
primary. The required source case exercises two receivers with the same layout
and different saved values.
[Saved record receiver](../../docs/conformance/sources/dispatch_saved_record_receiver.mwy)

Mutable and reference-bearing receiver layouts, named-field value histories and
restart histories still need qualification.

Bind transfers initialize qualified uninitialized cells. Write transfers replace existing
cells even when prior initialization or value facts are incomplete; a missing state or
missing destination cell remains unavailable. Every transfer creates its own destination
version, including equal-value replacement and self-assignment. Direct copies preserve
their source domain and same-value origin. When a value has no retained origin, a known
source version anchors that identity; otherwise the new destination version does.

Unknown RHS values in known storage use the full declared domain and conservative control
marks. Prior cell, operation and RHS controls accumulate. Stopped RHS expressions create
no write, and known bottom stays unchanged. Definition rows validate the newly initialized
destination version independently of the operation's normal observation. Before/after
snapshots and expression records preserve earlier copied values across writes and joins.

Expression records, wrapper associations, declared domains and snapshot rows share the
bounded allowance. Exact payload/work exhaustion, stale versions, wrong types, missing
rows and duplicate publication reject without changing prior records. These are structural
analysis facts; no proof query executes. The call-result consumer below adds declared
scalar domains. Scope/result transfers, broader alias/emission handling, restart resets,
arithmetic/guards and proof outcomes remain separate. Per-query logical charging is incomplete.

Snapshot capture dispatches expression handling only at result ports and avoids unused
operation lookups for unavailable or structural states. Definition associations use bounded
hash lookups while source construction and scheduling retain their original order. Domain
containment checks avoid allocating joined values; singleton and interval construction
charge only the elements materialized. Cell equality stops at differing initialization or
control tags, and joins traverse domains only when both inputs are initialized. These
paths preserve the 1000-matcher regression under the original work and payload limits.

Matcher and short-circuit conditions now retain their original input PointId, owner,
normal-shape status and dependency mark captured before checking the body. Repeated
source spans do not merge identities. Required evaluation adds no capture rows.
The bounded source map uses hash membership; qualification follows the existing ordered
branch edges and rechecks completed condition, arm and input points, exact region/branch
edges and independently observed predecessor/successor links.

Enclosing Then/Else regions contribute retained proof-control dependencies, including
short-circuit right operands. RHS checking inherits captured left-operand control for
values, writes, queries and scoped exits, restoring the outer flag on success/error. Parent
chains remain within one owner and use strictly decreasing PointIds; malformed or cyclic
ancestry rejects. Missing parent captures remain unknown, while a known dependency stays
dependent. A condition does not inherit the decision that it is computing.

Scalar guard records capture the immutable state and independently observed expression
fact at the scheduled Normal condition port, before either successor runs. Qualified
inputs retain the original true/false arm identities. Ordinary singleton booleans make
the impossible edge bottom. Full boolean domains restrict the qualified current local
on each live edge, preserving its optional version/origin and all earlier snapshots.
Joins combine the resulting domains; later assignments replace versions normally.

Restriction requires exact agreement between the condition's observed expression, current
state, local, optional version, domain, origin and clean control. Qualified reads retain
their original local independently of value identity, including after joins discard a
unique version. Groups and unchanged ascriptions preserve that association. Missing local
evidence remains conservative; literals and bottom gain no association. Copies read their
own destination local, even when they share an earlier value origin.

Parameter entries keep full declared domains. Refinement preserves absent versions and
origins after a merge; equal cell contents cannot establish storage identity or reuse a
read from a different state. Aliases, fields, receivers and temporary storage retain their
existing qualification boundaries. Call bodies, final dependency maps and frontend guard
caches supply no facts. Retained local identities share the expression/copy payload budget.

Captured proof control retains both successor states and marks RHS operations and
continuations. Missing guard records, unavailable condition facts or scalar dependency
without captured control leave observed successors unavailable. Later writes cannot restore
independent facts. Unreached predecessors and restart edges remain unavailable even beside
a known dead alternative. Missing knowledge never becomes bottom or establishes no mutation.

Short-circuit `&&`/`||` results now use qualified operand regions and scheduled normal
facts. The admitted left values select the bypass constant and the right operand's
true-edge/false-edge values. Nested logical results feed later guards and Bind/Write
transfers without changing independent matcher semantics. Each nonempty computed result
has a fresh expression origin and no local/version association, even when its domain
matches an operand. Direct copies retain that result origin and their own storage.

Missing live operand facts or control evidence remain unavailable. Skipped unsupported
expressions contribute no values; stopped/unobserved predecessors remain unavailable
under the current graph boundary, even beside a known bypass. Bottom has no origin.
Both operand control marks and enclosing captured control survive into later guards.
Operand/result owners, normal histories and boolean shapes are checked before atomic
publication; earlier reads and copied snapshots remain unchanged.

When an evaluated path ends in a stable boolean read, the enclosing matcher can
narrow that local to the selected value. The read must match the exact normal
snapshot, including for merged versions and transparent wrappers. A skipped path
joins with the evaluated state after refinement. Testing a stored flag narrows
its own boolean cell and leaves earlier observations historical.
[Short-circuit boolean reads](../../docs/conformance/sources/boolean_short_circuit_reads.mwy)

Direct boolean `!` complements the saved non-null operand domain. It swaps true
and false, preserves the full boolean domain, and leaves bottom empty. A live
result has a fresh expression origin. An observed operation preserves storage
and the matching normal result uses that operation's saved operand. Missing
evidence leaves the value unavailable. Known proof control propagates to the
result and its consumers.
[Boolean negation and operand order](../../docs/conformance/sources/boolean_negation_results.mwy)

When `!` projects a boolean primary, its operand comes from the saved step-zero
projection. An inline emission or eligible immutable record retains its saved
domain across later writes to the source. The qualified operation consumes
that history and the qualified normal result publishes its complement with a
fresh origin. Missing projection or operation evidence leaves the result
unavailable.
[Projected boolean negation across writes](../../docs/conformance/sources/projected_boolean_negation_results.mwy)

Direct signed integer `-` maps the saved operand at the checked result edge.
It omits the signed minimum from the finite set or interval and canonicalizes
the negated image. For example, a full `int8` domain produces `-127` through `127`.
A known independent overflow with no successful result makes the normal path
bottom. The operation and operand histories retain their original state.
Missing or proof-dependent evidence supplies no overflow pruning. Known proof
control still propagates.
[Saved result and runtime overflow](../../docs/conformance/sources/signed_negation_checked_result.mwy) ·
[Constant overflow](../../docs/conformance/sources/signed_negation_constant_overflow.mwy)

Projected signed integer `-` applies the same checked transfer to the saved
step-zero primary. An `int8` emission of `-127` yields `127` after its source
changes to `-128`. An immutable copy of the saved `-128` still overflows
after its source becomes `7`. The projection and operation retain their
histories when the checked normal successor becomes bottom.
[Projected signed negation across writes](../../docs/conformance/sources/projected_signed_negation_checked_result.mwy)

Direct `bits.not` complements the saved integer operand at ordinary completion.
The transfer preserves width and signedness, maps finite sets exactly and
reverses interval endpoints. For example, a `uint8` interval from `0` through
`31` maps to `224` through `255`. Aliases and receiver calls use the same
transfer. A live result has a fresh expression origin, and a saved copy keeps
its domain across later source writes. The operation and result qualify
independently within the work and storage limits.
[Direct bitwise complement across writes](../../docs/conformance/sources/direct_bitwise_complement.mwy)

Projected `bits.not` reads the saved step-zero primary. An inline emission
keeps its domain through tail writes. An eligible immutable record keeps its
primary through copies and later source writes. Projection, operation and
normal completion require independent observations. The result uses the same
width-specific transfer and receives a fresh origin.
[Projected bitwise complement across writes](../../docs/conformance/sources/projected_bitwise_complement.mwy)

Direct `bits.and`, `bits.or` and `bits.xor` use the integer values saved after
each operand. Finite operands use every pair and canonicalize the result to a
set or its hull. An interval operand yields the full declared integer range.
Ordinary completion gives the result a fresh origin. A write during the right
operand preserves the earlier left value. Missing histories leave the value
unavailable, and known proof control propagates to the result.
[Direct bitwise operand order and widths](../../docs/conformance/sources/direct_binary_bitwise.mwy)

An operand that projects an integer primary uses the value saved at its own
projection stage. The left projection completes before right evaluation, and
the right projection completes before the operation. Inline emissions and
eligible immutable record copies preserve their primary through source writes.
The operation and normal result qualify independently once the required
projection histories are available.
[Projected bitwise operands across writes](../../docs/conformance/sources/projected_binary_bitwise.mwy)

Direct integer `+` reads the saved operand values in evaluation order. Finite
operands contribute representable sums, and interval operands contribute the
sum hull clipped to the result type. A live checked result uses a fresh origin.
If independent operands admit only overflow, the operation keeps its incoming
state and the normal successor becomes bottom. Missing histories leave the
result unavailable, and proof-dependent overflow keeps its control mark.
[Successful sums and runtime overflow](../../docs/conformance/sources/direct_addition_checked_result.mwy) ·
[Constant overflow](../../docs/conformance/sources/direct_addition_constant_overflow.mwy)

Projected integer `+` uses the primary saved at each projected operand's own
stage. Inline emissions retain their original values through tail writes, and
eligible immutable copies retain their values through later source writes.
Finite sums and clipped interval bounds use the same checked transfer as
direct addition. Independent all-overflow inputs make the normal successor
bottom and preserve the projection and operation histories.
[Projected addition across writes and overflow](../../docs/conformance/sources/projected_addition_checked_result.mwy)

Direct integer `-` uses the same checked completion rules. Finite operands
contribute all representable differences in operand order. For an interval
operand, the hull runs from the left minimum minus the right maximum to the
left maximum minus the right minimum, clipped to the result type.
[Saved operands and runtime underflow](../../docs/conformance/sources/direct_subtraction_checked_result.mwy) ·
[Constant subtraction overflow](../../docs/conformance/sources/direct_subtraction_constant_overflow.mwy)

Projected integer `-` subtracts the right operand's saved value from the left
operand's saved value. Each projection uses the primary retained at its own
stage. This preserves operand order through inline tail writes and through
later writes to the sources of eligible immutable records. The checked transfer
discards unrepresentable differences and clips interval hulls. Independent
all-overflow inputs make the normal successor bottom and retain the projection
and operation histories.
[Saved operands and unsigned underflow](../../docs/conformance/sources/projected_subtraction_checked_result.mwy) ·
[Signed overflow across writes](../../docs/conformance/sources/projected_subtraction_signed_overflow.mwy)

Direct integer `*` retains representable finite products. With an interval
operand, the minimum and maximum of the four endpoint products give the hull
before clipping to the declared type. This also handles `uint64` products
above `i128::MAX`. If the independent operand domains yield no representable
result, the normal successor becomes bottom and the operation state is retained.
[Saved operands and runtime overflow](../../docs/conformance/sources/direct_multiplication_checked_result.mwy) ·
[Constant multiplication overflow](../../docs/conformance/sources/direct_multiplication_constant_overflow.mwy)

Projected integer `*` uses the primary retained at each operand's projection
stage. Inline blocks and eligible immutable records preserve their saved values
through later writes. The checked transfer retains representable finite products
and clips interval hulls even when a `uint64` product exceeds `i128::MAX`.
Independent all-overflow inputs preserve the projection and operation histories
and make the normal successor bottom.
[Projected products across writes and full-width overflow](../../docs/conformance/sources/projected_multiplication_checked_result.mwy)

Direct integer `/` uses the saved operands in order. Finite pairs contribute
representable quotients truncated toward zero. Pairs with a zero divisor or a
signed minimum divided by `-1` are discarded. An interval operand gives the
full declared result domain. If independent finite operands yield no quotient,
the normal successor becomes bottom and the operation state is retained.
[Saved operands and runtime division by zero](../../docs/conformance/sources/direct_division_checked_result.mwy) ·
[Constant division overflow](../../docs/conformance/sources/direct_division_constant_overflow.mwy)

Projected integer `/` uses the saved primary in either operand position. The
saved dividend and divisor retain their order through inline tail writes and
later writes to the sources of eligible immutable records. The checked transfer
keeps representable finite quotients, and an interval operand gives the full
declared result domain. Independent finite inputs with no quotient make the
normal successor bottom and retain the projection and operation histories.
[Saved operands and zero divisor](../../docs/conformance/sources/projected_division_checked_result.mwy) ·
[Signed overflow across writes](../../docs/conformance/sources/projected_division_signed_overflow.mwy)

Direct integer `%` uses the saved operands in order. Finite pairs contribute
remainders with the dividend's sign, including zero for signed minimum `% -1`.
Pairs with zero divisors are discarded. An interval operand gives the full
declared result domain. If independent finite operands yield no remainder,
the normal successor becomes bottom and the operation state is retained.
[Saved operands and runtime zero divisor](../../docs/conformance/sources/direct_remainder_checked_result.mwy) ·
[Constant zero divisor](../../docs/conformance/sources/direct_remainder_constant_zero.mwy)

Projected integer `%` uses the saved primary in either operand position. Inline
blocks and eligible immutable record copies retain those values through writes.
Finite pairs with a nonzero divisor give remainders with the dividend's sign,
including zero for signed minimum `% -1`. An interval operand gives the full
declared result domain. Independent finite inputs with only zero divisors make
the normal successor bottom and keep the projection and operation histories.
[Saved remainders and runtime zero divisor](../../docs/conformance/sources/projected_remainder_checked_result.mwy)

Direct `==` and `!=` comparisons on booleans and nullable booleans use the
value saved at the end of each operand. Null is a third alternative. If both
operands have the same known origin, only matching alternatives can reach the
comparison. For example, two copies of one nullable call result compare equal
even when the result could be false, true or null. Calls at distinct sites use
all pairs admitted by their domains.

A completed comparison gives its boolean result a fresh origin. A write in
the right operand preserves the earlier left-hand read. Missing input histories
leave the comparison unknown, and a stopped operand prevents its result. The
source fixtures check ordinary evaluation order and the required E222 diagnostic
for incompatible normalized union types.
[Copies and independent calls](../../docs/conformance/sources/boolean_equality_calls.mwy) ·
[Stopped operands](../../docs/conformance/sources/boolean_equality_stopped.mwy) ·
[Incompatible union types](../../docs/conformance/sources/boolean_equality_union_type.mwy)

Direct comparisons of non-null integers use the checked width and signedness
of both operands. For example, an integer known to be either 1 or 3 compares
unequal to 2. Two inclusive intervals that meet at one endpoint can compare
equal there. The analysis checks overlap without enumerating an interval.
Copies with the same origin compare only matching values. Independent call
results admit all pairs, including when the callee returns a constant.
[Integer calls and a right-hand write](../../docs/conformance/sources/integer_equality_calls.mwy) ·
[Right-hand underflow](../../docs/conformance/sources/integer_equality_stopped.mwy) ·
[Mixed signedness](../../docs/conformance/sources/integer_equality_signedness.mwy)

For direct `<`, `<=`, `>` and `>=` on non-null integers, independent operands
use their minimum and maximum values. If the left ranges from 0 through 20
and the right from 20 through 40, `left <= right` is always true.
`left < right` is false only when both equal 20. Copies with a shared origin
admit only equal pairs in their intersection. A guard uses the resulting
booleans to select its reachable branches.
[Integer extrema and a right-hand write](../../docs/conformance/sources/integer_ordering_values.mwy) ·
[Right-hand overflow](../../docs/conformance/sources/integer_ordering_stopped.mwy) ·
[Mixed signedness](../../docs/conformance/sources/integer_ordering_signedness.mwy) ·
[Nullable operands](../../docs/conformance/sources/integer_ordering_nullable.mwy)

A direct comparison between a stable non-null integer local and a compatible
constant narrows the local on each branch. Either operand can hold the constant.
The false edge uses the complementary comparison. For example, the right operand
of `n < 0 || n >= 0` sees only nonnegative values. Removing a value from a
finite set is exact. Removing an interior point from a larger interval preserves
the interval. Trimming an endpoint can produce an exact set of up to 16 values.

The analysis follows a literal through unchanged wrappers, immutable bindings
and a block's single qualified primary emission. The saved read must still
identify the current version after the other operand finishes. A merged local
without a unique version can be narrowed at the same snapshot. Reads of a
stored boolean and proof-dependent decisions supply no integer constraint.
Nested matcher arms retain each selected constraint.

Enclosing matchers join the operand histories that can produce each outcome.
The true edge of `&&` and the false edge of `||` use the completed right
operand's state. The other two edges can also use the state where the left
operand skipped the right operand. The evaluated state includes the left-edge
refinement and right-hand writes. A terminal comparison narrows the integer
only while its saved read still identifies the current version.

For example, `n >= 0 && n <= 9` admits exactly 0 through 9 on its true edge.
The true edge of `n == 1 || n == 5` and the false edge of `n != 1 && n != 5`
admit exactly 1 and 5. Transparent wrappers preserve the histories of nested
logical conditions. Joins retain exact sets within the domain limit and discard
unique versions when the paths disagree. Missing or dependent evidence remains
conservative.
Branch transfer reserves the work and storage for the entire join before
publishing its result.
[Guard evaluation and writes](../../docs/conformance/sources/integer_guard_paths.mwy) ·
[Compound guard writes](../../docs/conformance/sources/integer_compound_guard_writes.mwy) ·
[Alternate guard outcomes](../../docs/conformance/sources/integer_guard_alternatives.mwy) ·
[Range proof obligation](../../docs/conformance/sources/proof_integer_guard_range.mwy) ·
[Interior exclusion proof obligation](../../docs/conformance/sources/proof_integer_guard_exclusion.mwy)

Nullable integer equality checks the same width and signedness on both sides.
The integer alternatives use the same set and interval comparison. Null equals
null and differs from every integer, including zero. For example, independent
operands admitting `1` or null and `3` or null can compare equal only when
both are null. Copies of one result compare equal for every admitted value.
[Nullable values across calls and writes](../../docs/conformance/sources/nullable_integer_equality_values.mwy) ·
[Incompatible nullable integer types](../../docs/conformance/sources/nullable_integer_equality_signedness.mwy)

Capture, qualification and authority publication share existing work/payload limits.
Late identity, invalid boolean shape, duplicate publication and exact-budget failures
expose no partial result. Block statement duplicate checks use bounded hash membership
without changing source order. Structural regressions cover these internal transfers;
wider guards, broader place qualification and executable proof queries remain separate.
Complete transitive query/E225 qualification and per-query logical charging are unfinished.
Isolated list probes box their private checkers to keep recursive temporary stack use
small as capture metadata grows; existing probe limits and diagnostics are unchanged.

Normally observed scalar calls now retain their original checked signature, argument
PointIds, exact Returned edge and qualified entry control. These result observations
remain independent of operation observations and caller mutation inputs. A result-only
observation cannot create an operation or restore unavailable storage.

At the scheduled Normal port, saved argument expression facts supply data/control
dependencies independently of call-entry control. Later argument mutation cannot replace
an earlier argument's history. A known dependency propagates even when another
argument's history is missing. Independence requires known entry and argument
control. Null, boolean and supported integer results use
their full declared domains. A nullable boolean or integer adds null to the entire
non-null domain, even when a callee always emits the same value. Each call site
supplies a fresh expression origin with no associated local or storage version.
Direct copies, transparent wrappers and saved dispatch receivers preserve that origin.
Constant, empty, recursive and normally typed aborting bodies supply no specialization or
termination evidence. Missing state remains unavailable; known bottom has no origin.

The nested-call fixture reads the outer signed byte after the argument local has
been cleared and a second call has returned null. The stopped-argument fixture
checks the output prefix before the panic during argument evaluation.
[Nested nullable calls](../../docs/conformance/sources/dispatch_nullable_calls.mwy) ·
[Stopped call argument](../../docs/conformance/sources/dispatch_nullable_call_stopped_argument.mwy)

Reference/opaque arguments without scalar facts, float/string domains and non-scalar result
shapes retain conservative fallback. Owners, normal histories and operation/result agreement
are checked before atomic publication. Exact work/payload/argument limits and late failures
leave earlier records untouched. These internal facts do not execute proof queries or close
the remaining source-conformance gap. Wider block shapes, alias transfers, restarts,
arithmetic, guards and transitive query/E225 qualification remain separate.

Ordinary scalar block histories now retain exact owners, result shapes, parent consumers
and independently observed normal/result ports. Checked body metadata also retains exact
boolean/integer kind, width, signedness and nullability. Replay, endpoint and HIR-index
checks reject type changes even when shallow union shapes agree. Block reports preserve
that descriptor across repeated observations. Bounded header and endpoint checks use the
validated predecessor graph without repeating whole-block statement scans. Enclosing
branch ancestry retains independent, dependent or unknown control; a result-only
observation cannot restore a missing completion predecessor. Float, string, aggregate,
reference and dispatch result transfers remain separate.

Direct primary emissions retain original source points, target blocks, control ancestry
and independent initialization/statement observations. Scheduled capture saves the source
domain, local/version identity, origin and accumulated controls at the emission port.
Known scalar copies preserve ordinary storage so tail statements can continue updating it;
later writes never replace the saved emitted value. Missing sources, unavailable storage
and unsupported values remain unavailable. Known bottom stays distinct. Named aliases
and composed emissions retain their existing conservative fallback.

Emission histories do not publish completed block values or select result candidates.
Completed values combine accumulated completion dependencies with slot states at the
observed consumer. Exact shared work/payload limits, stale histories and duplicate
publication reject without changing earlier records. Source conformance expectations
and proof-outcome gates are unchanged.

Completion route qualification inventories original body leave facts, source points and
target owners. Missing/synthetic sources or missing nested bodies cannot establish an
absent leave route. Known sources must agree with captured scope exits and original graph
edges. An unobserved explicit leave contributes a missing input until its entry is proved
absent. Validated leaves seed absence; qualified body and continuation edges extend it
through nested scopes and acyclic tails. Unknown leave sources remain unresolved even when
an associated entry is known dead.

Scheduled storage joins may omit those qualified absent predecessors. Other missing
inputs and restart backedges remain unavailable. Observed leave, block-normal and block-result
ports preserve ordinary storage only with qualified scope identities and known control
authority. Existing boolean guards select available paths; dependent controls never gain
constant authority. Empty scopes, tail writes and direct guarded leaves preserve or join
historical cell versions separately from consumer facts. Unknown effects, unproved stopped
routes, unsupported shapes and incomplete control remain conservative. These
storage joins alone do not establish termination, per-query E225 availability or a completed
scalar value.

Scalar result slots now occupy a separate block-keyed immutable cell tree in each state.
Local storage keys cannot alias slot keys. Snapshot copies share unchanged subtrees. Slot
joins retain known initialized alternatives separately from an omitted primary: a conditional
cell stores the emitted domain and an origin only when every initialized alternative agrees.
It carries no local version and does not claim definite initialization. Missing slots and
opaque partial inputs discard that evidence; ordinary local joins remain unchanged. Bottom
clears both trees. Logical payload and newly allocated nodes share the existing bounds,
including conditional domains/origins and imports of both trees into the snapshot arena.

Qualified null/boolean/integer headers, including nullable boolean/integer results, retain
full declared domains and original scope owners/control. Nullable descriptors come from
checked types alongside validated layouts; a union member count cannot supply one.
Owner seeds and observed nested entries establish uninitialized slots;
an absent or repeated entry cannot invent or reset one. Unsupported shapes, missing state
and restart histories preserve their boundaries. Unknown entry control remains conservative.
Implicit null is not written at entry; it is materialized only at a qualified completed consumer.

Emissions initialize only known uninitialized target slots from saved expression values.
The copied domain and origin survive tail writes; no local storage version or borrow
authority is attached to the result slot. Controls accumulate from the entry and value.
Initialized, conditional, opaque partial, unavailable or missing slots are never overwritten.
Incompatible discarded emissions remain accepted and conservatively unavailable. The emission history
and new slot state reserve their combined payload before publication; budget or identity
failures leave earlier records unchanged. The completed consumer validates its state and
control history before publishing a block expression fact; proof queries remain unimplemented.

Snapshot rows retain independent, dependent or unknown completion control alongside their
before/after states. The existing predecessor traversal accumulates history through scope
entries, emissions, direct leaves, guards and scalar calls. Known bottom inputs contribute
no completion evidence; missing live history remains unknown. An entry control or known
slot value cannot establish completion independence. Tail dependencies do not rewrite an
earlier emitted value, and a known dependency cannot restore missing storage.

Guard authority and completion control publish together under the existing reservation;
dependent guards retain both successors. Calls reuse saved argument and entry dependencies
with their exact result sources. Later writes cannot replace argument-time evidence, and
callee bodies never supply specialization or termination proof. This qualifies dependencies
of observed continuations; it does not establish that execution returns. Exact row payload,
work and identity failures preserve earlier history. Broader effects and transitive per-query
E225 qualification remain separate.

Completion headers retain complete original body sequences/endpoints and entry dependency
marks, including nested bodies without scalar result slots. A separate normal/result
dependency permits a result to be absent only after its normal exit is proved absent;
the stored runtime edge inventory stays unchanged. Missing sequence items and incomplete
owners cannot establish that relationship. A `never` result alone supplies no absence.

Bounded absence propagation checks the complete captured edge inventory against the stored
source edges and requires every predecessor to be proved absent. It skips the additional
inventory/index pass when no qualified body headers exist. Observed ports, unresolved joins,
unknown leave sources and restart backedges remain explicit boundaries. Each absent port's
original owner/site is checked before snapshot joins omit it. Nested exits and acyclic dead
tails preserve emitted values and historical copies; live exits still join their domains and
retain identity only on agreement. Dependency marks survive independently of absence evidence.
Exact work/payload or identity failures expose no partial result. These structural checks do
not execute proof queries or establish termination.

Observed null/boolean/integer block consumers reuse the forwarding index with their exact
BlockResult source and original consumer PointId. Publication validates scope/slot owners,
declared shapes and the normal/result/consumer state and control chain. Initialized slots
copy saved domains and origins without local/version associations. Entry, value and
completion controls accumulate; unknown completion cannot be recovered from a known or
dependent slot. Candidate inventories and final mutable maps supply no replacement value.

A completed uninitialized slot produces null with a fresh consumer expression origin when
its declared domain includes null, without changing historical slots. A conditional slot
joins its retained emitted domain with null only when the result fits the declaration and
its entry/completion history is complete. The published value has no shared origin: the
omitted path contributes a distinct implicit null. Initialized slots retain their saved
domain and origin without adding null. Known guard pruning preserves the sole live path's
origin instead. Saved emissions and slots retain their original histories; subsequent
bindings establish ordinary copy identity.

Opaque partial, unavailable, missing and incompatible slots remain unavailable, even under
dependent control. Projected/wider conversions, other unions, unknown tails and restart histories
retain their existing boundaries. Bottom requires known bottom state; an
unobserved skipped body produces no fact. These values feed nested blocks, bindings, direct
copies, guards and call arguments; call results still use declared domains without inspecting
callee bodies. Exact work/payload reservation and identity checks precede atomic publication.
This structural coverage does not execute proof queries or close the remaining
source-conformance gap.

Direct-call argument sources reuse the existing expected-expression boundaries and
coercion qualifiers. Invocation arguments keep their original outer PointIds. A group
can place primary extraction at an inner coercion, with outer Forward or shared-region
wrappers; a block argument can place it at an expected emission inside that block.
The existing projection port identifies the source slot in the caller's scope. Owned
scalar primaries and counted shared-reference primaries already qualify through ordinary
locals, dispatch receivers and immutable receiver copies, including nullable conversions.
Whole-record and scalar arguments need no primary extraction. Direct shared forwarding
retains its region boundary, and exclusive-to-shared input retains its reborrow.

Each argument projection and source publication is independent of call operation/result
observations. Earlier argument links survive a later stopped input. Missing projection
or source evidence removes only its link; stale identities, caller scopes, canonical
storage and exhausted map/work budgets reject without partial publication. Duplicate
visits copy argument payloads once under the existing shared allowance. Call, coercion
and receiver control flags remain independent. Parameter/mutable-record/reference-load
and call-result sources retain their existing opacity, and shared-reference histories
remain Unknown. Qualification reuses existing descriptors and ports; it grants no
callee-derived values, loan authority or proof answers. Scalar-hinted inline blocks
retain their existing E212 named-field diagnostic, including through groups; explicit
record ascription supplies the record context.
Print/panic effects now aggregate the prefix, projection, streamed-part and terminal
ports actually encountered by each structural walk. Records retain panic/control
flags, checked total/stopped metadata and exact input roots or literal None markers.
Projection and output flags are separate: a Never primary can reach projection
without producing output. Prefixes and earlier parts survive a stopped operand even
when no terminal Operation port exists. A terminal print newline or panic publication
still requires the matching operation-owner registry.
Source owner/point, dynamic-parent, selector and stop checks precede aggregation.
Conflicting headers or part inputs fail closed, and repeated visits copy each part
once under the shared payload/work bounds. No operand is replayed and no edge is
added. These records describe observed structural stages, not successful I/O or
runtime reachability; Returned edges remain conditional.
Other encountered producers retain Unknown effects. Neither Unknown nor Call
establishes purity or independence. Stored
operations beyond a stopped RHS are not added unless their port is encountered.
Duplicate ports produce one effect entry. Registry and producer owner mismatches
are rejected, and lookup never rescans every producer for each port. At most
262,144 effect entries are retained in addition to the bounded walk reports.
Shared work charges cover entry/port visits and lookups before map growth; failure
returns no partial effect map or report collection. Existing graph metadata and
conservative dependency marks remain unchanged.
A bounded call graph now groups those typed call sites by caller and callee owner,
retaining exact operation points and independent body entries. All entries remain,
including unused functions and an empty program. Missing-source ports and backedge
positions retain their exact identities beside each entry; they do not become call
edges or establish complete effects. The graph caps entries at 65,536, call sites
at 262,144 and copied boundaries at 917,504, with shared work charged before growth.
Invalid ownership, identities or exhausted bounds return no partial graph.
An iterative component pass validates adjacency/site membership and partitions
owners into deterministic groups. It traverses the call graph and its reverse with
bounded explicit worklists, avoiding recursion proportional to graph depth. Groups
and their owners are sorted; multiple owners or a self-loop mark a recursive group.
An independent three-owner reachability oracle and a deep-chain regression check
the partition. Restart backedges remain separate. These groups prepare later
analysis; they do not execute or enter callees, summarize effects, establish
termination/purity, propagate backedges or enable proof results.
Component condensation now retains internal call sites separately from grouped
cross-component sites, using the same canonical component IDs. Partition and site
membership are validated before allocation; each original call appears exactly
once. Original body entries and missing/backedge evidence remain available in the
retained call graph. Condensation and ordering cap owners/groups at 65,536 and
sites at 262,144, with shared work charged before growth.
A bounded iterative ready set orders analysis of callees before callers. Distinct
target groups count as dependencies; parallel call sites are preserved without
inflating dependency counts. The smallest ready component ID resolves ties.
Invalid targets, duplicate sites or a remaining cross-group cycle return no partial
order. Internal recursion stays within its group. This order prepares later
analysis; it neither schedules runtime calls nor supplies complete effect summaries.
Successful ordinary function Bind definitions now retain one entry-to-normal
statement edge after signature/body checking, using the exact registered function
ID. Statement identity and the independent function-body owner are validated;
shared work and edge limits precede publication. Repeated identical registration
is idempotent, while conflicting identities or exhausted budgets publish no new
endpoint. Definitions do not traverse or execute their bodies: an unused `never`
body does not stop declaration completion, while a call returning `never` still
lacks normal continuation. Program-entry store walks now cross these definitions.
Module function definitions and typed re-exports retain the same completion edge
after all signature, scope, duplicate-export and declaration checks succeed.
The export helper returns the exact declared or resolved function ID after module
registration, including definitions that allocate nested functions and aliases
of imported functions. The existing completed-function validator preserves the
statement/module owner and independent body identity, with the same atomic work
and edge limits. Export completion does not enter the body, imply a call returns,
or change module initialization order. Failed exports publish no completion edge;
public-signature, type, duplicate and capability diagnostics remain unchanged.
Explicit `<Name> : ...` type-alias declarations, including exported aliases,
retain bounded statement-completion edges after required construction and all
declaration/export checks succeed. The checked statement identity is sufficient;
no type payload, runtime type storage or new type ID is retained for the edge.
Computed aliases keep their original logical charges, input restrictions, error
order and root restoration. Aliases inside required type blocks still use the
required evaluator directly and add no runtime statement endpoints; existing
required expression/read metadata is preserved. Failed construction or declaration
publishes no alias endpoint. Completion never bypasses an earlier stopped path.
Immutable, unannotated bindings of resolved function items and the current
foundation modules/callable items also retain bounded statement-completion edges.
Classification uses the resolved value, which is declared unchanged; publication
follows successful declaration, preserving duplicate-name and lookup errors.
Function aliases accept registered slots whose bodies are still being checked,
including self/forward aliases. They never traverse the target body or imply that
a later call returns. Foundation classification includes module aliases,
print/panic, string-copy, copy-query and bit-operation identities; it does not
admit execution of unsupported calls or proof queries.
Resolved type values and foundation type identities now share that bounded
classification. Ordinary annotated meta bindings publish only after `meta_binding`
and declaration succeed. Named meta exports publish only after export validation
and module registration. The original payload is preserved without additional type
copies, runtime fields or storage. Type-query operands remain unevaluated, and
shadowed `Type` names retain ordinary lexical meaning. Required-only helpers and
their logical costs remain separate from statement completion; E220 and ordinary
errors precede publication. Graph exhaustion still reports B001, and proof outcome
gates are unchanged.
Immutable, unannotated aliases of resolved static constants also publish bounded
completion after declaration. `proof.revision` and its aliases retain the existing
`uint32` payload; classification follows the resolved value, never the name.
Annotated and mutable copies still use ordinary runtime storage and scalar-read
operations, including their width checks. Shadowed record fields remain ordinary
data. Required-only static producers and aliases keep their evaluator paths and
logical costs without gaining runtime statement endpoints. This adds no constant
evaluation, payload copy or proof outcome; failed declarations publish no endpoint.
Scoped-control aliases now capture the resolved target and owner for bounded
completion validation. The original value retains its leave/restart flag unchanged.
After successful declaration, a charged active-frame lookup requires the target to
belong to the current owner before publishing Entry-to-Normal. Alias creation adds
no scope exit, restart site or backedge and does not change reachability. Actual
calls retain their existing argument, function/lifetime and control checks and
their separate exit/restart edges. Inactive or foreign metadata and exhausted
budgets publish no endpoint; ordinary lookup/declaration errors remain first.
File-module aliases now retain the exact backing LocalId in their completion
marker. Bounded lookup validates both local storage and exports registration after
successful declaration, preserving the original type payload without another
shape copy. Alias creation adds no module-body execution or extra storage; global
module identity may be aliased within a function while the statement retains its
own function owner. Privacy, required-read eligibility, annotated/mutable alias
gates and runtime module-capture restrictions remain unchanged. Required-only
evaluation keeps its existing path; alias creation does not initialize a module.
Synthetic module-initializer bindings now retain the exact expression point
returned by `module_value_point`, after module and documentation checks succeed.
The helper exposes the existing checked root without adding a point or evaluating
the body again; expected-value wrappers and prior module/docs state are preserved.
Storage operations validate the root's parent, owner, block and completion, then
connect statement entry to input evaluation and input normal completion to storage
and continuation. The existing three-edge/work bounds apply atomically.
Program-entry reports can now collect initializer effects in module order. An
emission does not complete initialization: tail effects precede materialization,
and stopped/Never inputs have no path to the store or later modules. No empty-HIR
bypass or unconditional completion is added; errors publish no outer storage
operation and original privacy/export/initialization checks remain authoritative.
Forward-function groups retain the actual reserved FunctionIds and a
checked point/site anchored at the first source signature. IDs are captured before
nested body checking can allocate more functions. The group finishes only after
every definition succeeds; completed body/owner identities, reservation order and
bounded work are validated before one Entry-to-Normal edge is published. Statement
site context is restored after checking, retaining an empty lifetime wrapper when
needed. Function bodies are independent; unused `never` functions do not prevent
group completion, while actual Never calls still lack continuation.
Block and ordinary/composed dispatch sequences use the checked group point. Real
None prefixes remain explicit and are never skipped. Named immutable exported
forward definitions at module top level fulfill the same reservations. Their public
signature comes from the explicit forward header; an omitted definition result uses
that signature, while explicit annotations must match. Ordinary exports still require
their existing annotation. Scope, collision and budget checks remain authoritative.
Exports publish only after every definition and documentation check succeeds;
non-top-level forward exports remain gated. Documentation links resolve to exact
peer definition locations in either order, preserving public/private visibility.
Ordinary record and subrecord copies retain runtime storage operations and checked
initializer inputs. Required-evaluation record aliases use temporary scratch values
with no runtime locals or statement points; their enclosing declaration completes
only after checking succeeds. Successful reads retain the original input/storage
identity and whole-ancestor eligibility/error evidence. Scratch aliases do not
invent runtime reads, and neither kind of copy bypasses a stopped predecessor.
Focused tests pin scope, budgets and proof-derived input rejection; source cases
exercise inline storage independence, imported staging, errors and panic ordering.
Pending query bindings, copies and discarded query forms now publish bounded
statement completion after annotation and name checks. The checker retains exact
query IDs and distinguishes creation from copying; point, owner, site and closed
or currently active budget-root identities are validated before publication.
Aliases retain their original query origin and root, and cross-function capture
still fails E223. Completion introduces no runtime query edge or descriptor storage,
does not bypass stopped predecessors and grants no proof outcome. Metadata identity,
work or edge exhaustion publishes no endpoint; final proof evaluation remains gated.
Heap handles keep their separate runtime value path. There is no general bypass
for empty HIR statements. Completion edges are structural connectivity, not
evidence that a runtime path is reached.
The report is internal structural metadata, with no proof/data propagation,
restart-header analysis or termination inference. Proof outcomes remain gated.
Type predicates and explicit ascriptions retain exact operand roots and distinct
operation/result stages and the actual changed decision, including no-op ascriptions
whose HIR wrapper is erased.
Operand completion precedes result availability; never operands retain entry only.
Target construction keeps its original compile-time order and error precedence,
including target errors after a never operand. Required target reads are not
runtime operand links. Stage publication follows existing ascription acceptance
checks and retains neither target descriptors nor evaluated predicate answers.
These bounded links preserve boolean predicates, E208, ownership and proof gates;
they introduce no runtime cast or additional type-shape copies.
Ordinary dispatch blocks retain exact receiver roots and the existing `$` local
and body identities. Entry reaches receiver evaluation through the block prefix;
receiver completion precedes initialization of that local and the immediate
checked body successor. An empty body completes after initialization. Synthetic
prefix markers remain explicit. A successfully checked forward group is the next
source point; unknown entries are not skipped. Stopped receivers have no
initialization/result link, and stopped bodies have no result link. These bounded
stages preserve
expected typing, nested receiver scope, permission/lifetime checks and call-return
conditions without inventing source statements.
Grouped composition links exact checked child roots, and plain partial blocks
connect through existing body endpoints while allowing outer fields to be supplied
elsewhere. Composed dispatch retains its separate partial-record checking path
and now captures receiver/local/body identities for the same bounded prefix stages.
Partial mode, expected slots and caller-specific error order remain unchanged;
the ordinary caller's early exclusive-receiver gate is not imposed here.

Dispatch reports now retain independent receiver-initialization and result visits,
with the exact input point, receiver local and shallow shape, body, checked body
completion and control. Receiver completion and shape are captured separately from
the body's result before HIR transfer and participate in exact replay/observation
identity. Stopped receivers produce no dispatch observation; stopped bodies can
retain initialization alone.
The body keeps its own effects, and conditional receiver calls keep their return edges.
An observation does not prove reachability or copy/move authority.

Validation checks complete points, owners, parent/block relationships, the body's
synthetic receiver Bind, local/dispatch registration and the leading None slot.
Immediate and final statement sites must match their checked identities. Exact
dispatch and body endpoint edges preserve empty bodies and opaque successors;
initialization never skips an unknown entry to reach a later statement.
Each record has fixed-size metadata and shares work/map limits with other effects.
Receiver values and body statements are not copied. Duplicate visits merge flags;
conflicts or exhaustion publish no partial collection. Ordinary/composed checking,
receiver immutability, loans, lifetimes and proof-outcome gates remain unchanged.

Result-source publication adds full stored-statement/sequence, enclosing-owner,
span, completion and layout checks before indexing dispatch body slots. It keeps
ordinary block observations separate and preserves result-only observations without
inventing an initialization visit. Stopped receivers or bodies publish no result row.

Record-context equality retains both exact composed operand roots for ordered
sequencing, including scalar-primary comparisons. Existing hinting, contextual
widths, projections and once-only effects are preserved.
Binary operand contexts discard Never hints before selecting the other operand's
type or an enclosing arithmetic width. A checked Never left operand supplies no
value type to a later constructor; useful numeric and boolean contexts remain.
The later operand is still checked for names, explicit annotations and operator
errors even when it will not run. A known Never left call bypasses record composition
so coercion cannot create a normal binary operand. Full-record equality, required
evaluation and the shared composition helper retain their existing rules.
The composed fallback retains its exact nested source and classifies forwarding,
new conversion and stopped input before coercion changes the HIR type. Forwarding
links source completion directly to the result; conversions use a distinct
operation stage. Stopped inputs retain entry only, even when existing coercion
gives them a non-Never result type. Existing inner wrappers are not mistaken for
new conversions. These bounded links retain no aggregate type copies and do not
replay acceptance; the final type does not prove that a stopped operand returns.
Non-required expected-value contexts retain a caller root and a distinct raw
source, preserving inner branch/call identities and their result conditions.
Captured expected-value decisions connect forwarding, optional primary extraction
and conversion without bypassing raw effects. Direct Never retains entry only;
a Never primary reaches projection but has no result link, even when coercion
changes the final HIR type. Existing inner wrappers are not reclassified as new
work. Shared reborrows and unchanged shared forwarding retain their own paths.
Required checking and source-free expected-value helpers gain no runtime stages;
logical budgets, typing, E207 and loan authority remain unchanged.
Ordinary non-short-circuit binaries retain exact operand roots and actual primary
projection decisions. Entry reaches left evaluation, its projection precedes right
evaluation, and right projection precedes the operation. Binary stages and the
adjusted operand sequence publish atomically; no parallel link skips projection.
Integer arithmetic requires a checked-success edge for overflow/divisor checks;
floating arithmetic, bit functions and comparisons use ordinary result edges.
Stopped operands or projections suppress later stages. Short-circuit graphs keep
their existing branches. Required-only value construction adds no runtime nodes,
and required AST checking retains its prior sequence-only metadata. These stages
retain no aggregate type copies and do not evaluate proof outcomes.
Projected shared borrows retain bounded plans captured during checking: exact
parent roots, new temporary local/statement identities, owned field reads,
intermediate reference loads, final field-address paths and existing reborrow
sites/modes. Temporary materialization follows source evaluation only when the
parent helper creates that storage; existing reference values are not materialized
again. Stage edges follow the checked order into reborrow and result availability.
The final address path does not load its referent. Stopped parents have only an
entry link, and unknown call effects retain their own return conditions. These
links use the shared edge budget without inventing source points, reconstructing
order from spans, extending lifetimes or granting loan authority.
Owned field steps also retain the actual narrowing decision. A captured conversion
follows that field selection before further projection, an intermediate load or
reborrow. Nested narrowed fields retain separate conversion stages, and unchanged
fields gain none. Fields selected after an intermediate load preserve their
existing behavior without narrowing. Conversion edges share the graph budget while
path-step counts retain their existing limits. Guard requirements, stopped parents,
temporary materialization, site/mode identities and loan checks remain unchanged.
Ordinary place borrows retain the checked local/field path, canonical emitted-slot
storage and shared/exclusive mode. Root and field-address stages lead to reference
creation without an evaluated operand or pointee read. Field/type validation uses
the source local's declared type, retaining that identity when aliases share a
canonical slot. Shared reference-cell borrows retain the cell's identity. Exclusive
scalar targets preserve root/final-field permissions, record-shape restrictions and
identical emitted backing requirements. Wider exclusive shapes remain gated;
alias bookkeeping and loan/lifetime checks are unchanged.
Standalone temporary borrows retain exact initializer roots and existing local/
statement identities. Initializer completion precedes cell materialization and
reference availability; `never` inputs allocate no cell and gain no result edge.
A reference-valued initializer is stored in a distinct reference cell. These links
preserve the original statement lifetime and do not duplicate projected or indexed
parent staging. Type comparisons are charged; publication uses the shared edge budget.
Named scalar-reference emissions use the same bounded sets at their canonical
slot root. Sibling aliases share later retargets; ordinary copies keep snapshots.
This does not enable exclusive-reference carriers or mutable exclusive-reference
fields: existing capability gates remain.
Ordinary record bindings retain origins for scalar-reference fields in nested records initialized
by direct blocks or copied from another tracked record. Mutable whole-record
replacement, nested reference-field writes and subrecord replacements conservatively
merge old/new owners at the selected path. Previous copies retain their snapshots,
and unrelated sibling paths stay unchanged. Nested field/subrecord projections
preserve those owners, and later owner marks reach reads. Named record emissions
retain source snapshots. Traversal is capped at 32 levels and 256 visited record
fields and uses the existing analysis budget. Unknown field origins retain known
possibilities but remain incomplete. Ordinary type and ownership checks still apply.
Record composition retains the source temporary's origin snapshot and maps fields
by name, including when destination positions differ. Conditional named/composed
alternatives merge known owners and retain incompleteness from unknown sources.
Later source writes do not change a composed snapshot. Checked wrapping/narrowing
of one record shape with null retains the same field paths, including nested
nullable fields. Known null contributes no owners; unknown sources stay incomplete.
Unions with different record shapes do not share field-index metadata. Shared
list-element borrows retain the container owner through ordinary reference-free
list/record views, copied views, nested indices and scalar reborrows. Owner sets
remain whole-container and conservative. Reference-free views retain these owners
when stored in nested record fields, copied/composed or wrapped in nullable records.
Supported mutable record-view fields merge old/new owners while earlier copies
keep snapshots. Mutable list-view fields retain their existing bootstrap gate.
Temporary borrows retain their existing statement-owned storage IDs as origins,
including shared element borrows over temporary lists. Initializer/control marks
remain attached to that storage. These marks do not extend lifetimes or change
ordinary expiry errors. Direct temporary carriers snapshot their reference/record
contents. Copying those contents recovers external pointee origins, including
nested record fields and empty-path reborrows, without treating the temporary
cell as the pointee. One-level aliases to named reference cells retain bounded
sets of checked root/field locations, including nested fields and transparent
reborrows. Mutable carrier retargets conservatively merge old/new locations;
earlier carrier copies retain their sets and earlier value copies retain their
pointee snapshots. Unknown alternatives preserve known locations but remain
incomplete. Cell sets are capped at 256 locations and use the analysis budget.
Ordinary cell-borrow and expiry checks remain unchanged. Named and temporary
carrier chains resolve one stored cell layer per dereference, with at most 64
layers and 256 locations per expansion. Traversal uses the analysis budget and
reports B001 on exhaustion; dependency lookup visits each cell location once to
avoid cycles. Unknown alternatives retain known possibilities without becoming
complete. Lexical named carrier emissions retain cell sets at the emitted slot's
canonical root, so sibling aliases share retargets while ordinary copies retain
snapshots. Completed records retain carrier-cell locations by field path through
construction, copying, composition, nullable wrappers and direct/nested reads.
Field/subrecord writes merge selected cell sets while preserving sibling fields
and prior copies. The existing depth, field-count, cell-count and work limits apply;
unknown alternatives remain incomplete. References to records containing borrowed
fields also retain root/field locations through copies, retargets and record-stored
views. Dependency reads follow only addressed record prefixes, including nested
reference cells; unknown locations remain incomplete. Direct shared record-view
arguments now retain both matching owned-field projection owners and nested stored
shared-reference owners through the borrow contract. Matching ignores private body
choices and preserves unknown alternatives. Carrier-valued fields reuse bounded
shared cell expansion, including nested fields and retargeted cells. Shared chains
ending in concrete borrowed records expand their locations before matching both
stored and owned-field candidates. Nested borrowed-record view fields follow a
bounded type/location worklist with shared visit and depth limits. Unknown nested
locations remain incomplete and their types are still traversed for matching
descendants and capacity checks. Shared targets may also be a single record shape
plus null, including through chains and nested views. Known null contributes no
stored owners; unknown fields or locations remain incomplete and heterogeneous
record layouts stay separate. Calls covered by the scalar-reference
borrow contract retain compatible argument origins using exact pointee types and
reference modes. All matching arguments remain possible sources, regardless of a
private function-body choice. Unknown candidates keep results incomplete; nested
argument traversal is bounded and never replays calls. Ordinary return/ownership
checks still run. Returned shared carrier chains retain cell locations from all
compatible shared argument layers, including copies and nested calls. Deeper
inputs contribute compatible inner cells through bounded expansion. The terminal
view must have no borrowed components. Unknown arguments or intermediate cells
keep sets incomplete; type/call depth, capacity and work limits remain explicit.
By-value record arguments also contribute stored carrier candidates through
nested and nullable fields, including inline construction, copies and composition.
Known null contributes no cells; unknown matching fields keep results incomplete.
Direct borrowed-record arguments also contribute contract-projected reference-cell
locations and stored carriers through nested/nullable owned records. Unknown
locations or matching fields remain incomplete. Shared input chains ending in
borrowed records expand to those locations before returned-cell matching, including
nullable targets. Temporary chains retain their ordinary statement lifetimes.
Nested borrowed-view fields also participate in returned-cell matching through a
bounded type/location worklist. Shared visit and depth limits apply across all
descendants, even when their locations are unknown or empty. Direct shared results
pointing to concrete records containing references retain locations from all
exact-compatible shared arguments, including copies and nested calls. By-value
record containers also contribute matching stored views through nested/nullable
fields, copies and composition; null containers contribute no locations. Unknown
matching fields stay incomplete. Shared input chains can supply exact-compatible
inner record-view locations through bounded expansion, including chains stored in
record fields. Unknown intermediate cells remain incomplete and temporary chains
retain ordinary statement lifetimes. Borrowed-record inputs also contribute
projected subrecord locations and nested stored views through the bounded
location matcher, including mixed and unknown candidates. Known record
locations do not make unknown contained-reference origins complete. Returned
shared record views may target a nullable single-record shape as well: a null
value still has its real storage location but contributes no contained reference
owners. Returned shared carrier chains may end in borrowed records as well.
Compatible intermediate carrier locations are retained before terminal expansion,
including carriers stored in borrowed records. Unknown layers remain incomplete.
Direct record-valued calls retain ordinary shared-reference field origins through
public argument matching, including nested named fields, copies and nested calls.
All compatible arguments remain candidates; unknown inputs keep snapshots
incomplete. Carrier-cell fields also retain locations through copied/nested results
and later origin queries, including borrowed-record views. Direct carrier-field
access on call expressions is supported. Direct ordinary reference projections and
projected subrecord copies/compositions retain the same origins and carrier
snapshots through bounded owned-field paths. Source queries share nested-call
depth without replaying calls. Shape-preserving nullable record wrapping and
narrowing retain these call origins, including projected subrecords and carrier
fields. Field and coercion traversal share the bounded path budget. Known null
contributes no owners; unknown arguments remain incomplete. Wrappers that change
record shape and heterogeneous result layouts remain separate. Internal path
discovery retains bounded record-shape selections at heterogeneous union boundaries
and marks unsupported borrowed alternatives. Positional origin storage excludes
these qualified paths. Separate bounded snapshots own shape selections and retain
ordinary origins and carrier locations without crossing shapes. Local narrowing
reads select exact keys; absent entries stay incomplete. Ordinary bindings
capture root record-to-union widening and exact union copies.
Known null contributes no owners, while unknown sources remain incomplete. Copies
preserve their prior snapshots. Whole-container and addressed-prefix dependency
traversal follows shaped origins and carrier locations, including later pointee
marks; marked guards still cannot narrow ordinary types. Nested immutable
union-field construction captures checked initializer alternatives, including
conditional and nullable fields. Subrecord copies/projections preserve field and
shape offsets through outer narrowing. Alternative owners are combined; unknown
sources keep snapshots incomplete. Composition temporaries retain immutable
snapshots and map destination field names to source indices and shape offsets.
Mixed direct/composed alternatives share the same bounded merge; later source
replacement does not change prior copies. Capture does not replay initializers.
Named emissions capture shaped snapshots before slot registration.
Sibling aliases merge possible owners and carrier locations at the canonical slot
root; missing alternatives remain incomplete. Lexical reads and later dependency
marks use the shared root, while ordinary copies keep prior snapshots.
Ordinary mutable bindings retain old and new owners across
whole-value replacement, including nested union containers and carriers. RHS
snapshots are built before storage changes, so self-assignment reads prior metadata
and failed merges preserve it. Earlier copies retain their snapshots. Null or
independent overwrites do not erase earlier owners; unknown alternatives remain
incomplete. Mutable named slots also merge whole-slot retargets at the canonical
root, preserving sibling visibility and earlier copies. Completed mutable fields
and mutable descendants capture final canonical slot snapshots, retaining lexical
updates. Owned concrete-record field/subrecord writes merge qualified prefixes and
preserve sibling metadata and prior copies. Writes through union interiors retain
their concrete-storage gate. Statement-owned temporary values retain shaped
snapshots on their existing storage IDs. Direct dereferences and reborrows recover
those snapshots through bounded concrete field paths, keeping external pointee
owners distinct from temporary storage. Copies retain their contents after source
replacement; null/unknown distinctions and E303 expiry remain unchanged. Named
shared views of record/null unions retain bounded owner locations through aliases,
stored fields and retargets. Dereference reads merge exact shaped snapshots across
those locations, preserving prior copies, null contents and unknown alternatives.
Concrete record prefixes are checked before applying field indices; prefixes that
cross unselected heterogeneous shapes remain incomplete. E302/E303 ownership checks
are unchanged. Shared carrier chains ending at record/null unions retain locations
through bounded cell-layer expansion, including named/stored chains, retargets and
prior copies. Unknown layers remain incomplete; the new classification does not
cross exclusive edges. Returned carriers with at least two shared-reference layers
match record/null-union terminals through the public borrow contract, including
direct/deeper inputs and supported stored or projected record fields. All compatible
candidates remain possible; unknown candidates and untraversed unmatched union
inputs keep results incomplete. Nested-call depth and analysis budgets remain shared,
and matching does not replay calls or inspect private bodies. Direct returned
shared record/null-union views also retain exact owner locations through direct,
deeper and stored shared inputs. Exact owned union projections from borrowed
records retain concrete field paths alongside compatible stored candidates.
Owned record/null unions also contribute exact/deeper shared-reference candidates
through variant-qualified stored snapshots. Direct and deeper shared-union arguments use
bounded cell expansion before the same discovery for record-view, union-view and
carrier results. Unknown intermediates or contents remain incomplete; exclusive
edges remain unsupported. Union views stored in owned record arguments use concrete
field paths before the same shared-layer expansion, including nested fields and
unknown contents. Borrowed-record union fields resolve their concrete field address,
read the stored view, then expand remaining shared layers through the same matcher.
Nullable and unknown owners retain their completeness state. Typed borrowed-record
continuations resolve variant-qualified snapshots, expand shared layers and traverse
concrete fields with cumulative depth across union-to-record transitions and the
shared work ledger. Supported borrowed record/null-union continuations use the
same traversal, preserving exact variant identities through differing layouts.
Unknown contents remain incomplete; unsupported members and exclusive edges retain
their gates. Different layouts never become ordinary
field paths. Unsupported borrowed contents and owned projections inside variants
remain incomplete. Shared concrete-record field reads and copies resolve stored
origins through all known returned locations, including hidden union candidates.
Concrete owner prefixes and leaf types are checked; unknown alternatives remain
incomplete. Nested/nullable records retain their paths and null contents. Stored
shared carrier fields also recover their cell locations through these views,
including deeper carriers and stored record/union views. Unknown
owners or contents stay incomplete. By-value union calls retain variant-specific
origins for supported shared reference leaves with reference-free pointees, matched
against every compatible public input. Copies and nested result paths keep those
origins; callee bodies and runtime variants are not selected. Supported shared
carrier-cell result leaves also retain public-contract locations, including deeper
carriers and stored record/union views. Origin and cell completeness stay independent;
unknown and unsupported inputs remain incomplete. Owned by-value record/null-union
arguments contribute compatible shared-reference origins through exact variant-key
snapshots, including nested owned fields and inline call wrappers. Null contents
contribute no origins; no private runtime variant is inferred. Shared carrier leaves
also expand stored cell snapshots to reference-free terminal origins, preserving
unknown layers and compatible record projections. Borrowed concrete-record and
nullable-record terminal contents also use bounded location-based traversal,
including stored references and owned-field projections. Structural depth includes
the enclosing variant path. Supported borrowed heterogeneous record/null-union
terminals resolve exact location-backed snapshots through cumulative record/union
transitions, preserving null and unknown contents. Borrowed primary values and
unsupported members remain incomplete. Direct, deeper and record-stored borrowed
union origin arguments use the same variant-aware traversal, preserving caller
depth when fetching input locations. By-value union arguments also contribute
returned cell locations through expression-backed variant snapshots, including
record/union views, deeper carriers and typed continuations. Unknown candidates
remain incomplete; concrete prefixes never replace variant-qualified paths.
Shared returns of supported
scalar/list/record views retain
origins through the general contract's
record-field/list-element projections when referenced inputs/results have no
borrowed components. Concrete by-value records also contribute shared-reference
fields, including nested named fields, when their primaries have no borrowed
components. A single record shape may be wrapped in a nullable union, including
nested named fields. Known null contributes no owners; unknown matching fields
keep results incomplete. Heterogeneous union layouts are not combined. Traversal
uses bounded field paths and the existing analysis budget. Bounded shared-reference
chains can also supply their stored view owners, including named, temporary and
record-stored carriers. The innermost shared view must have no borrowed components.
Each stored-cell layer preserves known locations and incomplete alternatives;
unknown cells or stored origins keep matching candidates incomplete. Type traversal
and cell expansion retain depth, capacity and analysis-work limits.
Whole-container owners are retained conservatively, including direct record/list
views and nested projections.
Unknown matching arguments keep results incomplete. Calls with other borrowed
aggregate shapes, unsupported borrowed-record contents and reference chains,
allocator-bound pointees or broader return shapes,
and heterogeneous record unions remain separate. Callee effects and data/control
summaries are not supplied by this origin mapping. Precise overwrite/
join rules, function summaries, restart backedges and termination dependence
remain prerequisites to admitting flags or evaluated answers.

Ordinary typing and ownership validation finish before the pending-evaluation gate,
including uncalled function bodies and runtime-skipped branches. Earlier query
copies do not replace the original diagnostic location. Type arguments discover
file imports normally; checking never executes their startup code.

Type-only calls charge one invocation step and construct their written type
argument in a required root at the call span. An existing outer root supplies its
remaining counters and original span. Ordinary extent restrictions remain active;
computed operands temporarily enter required-input mode. Arity checks precede
construction, and failed arguments do not allocate pending query metadata.

Each admitted query retains an index into its outer root's logical ledger. That
ledger is saved when the root exits, including work after the query and any sticky
budget failure. Queries in the same root share it; independent calls start fresh
ledgers. Copies reuse the query index without replaying argument construction.
Pending bindings and expression statements start a construction root at the
statement span, or share an existing outer root. Each charges its statement and
call or copy read; grouping is free. Explicit annotations construct their written
type in that same root, charging aliases and direct descriptor names alike.
For a new query, annotation work and budget failure remain in its retained
ledger. Independent statements start fresh budgets; copied query IDs still refer
to their original observations. Unannotated copies add no constructor work.
Malformed annotations keep their original errors and ordinary extent restrictions.
Required-block descriptor construction remains gated; skipped required branches
do not prepare queries, while ordinary checked bodies still validate their queries.
This retains accounting for future evaluation; no proof outcome is produced.

The parser retains up to 64 explicit type arguments using supported type syntax;
nested generic types and value arguments remain unavailable. The copy query accepts
exactly one type argument and no value arguments. The queue caps at 4096 calls;
copies add no entries. These are B001 bootstrap limits, not E220 logical accounting.
Query evaluation, scalar projections, assertions, place queries, required-block
query construction and general generic specialization remain unavailable.

## Logical required-evaluation accounting

Existing required type roots now carry an independent logical ledger. Each
materialized type node charges one evaluation step and one constructed type node,
including copies and repeated materialization. Nested computed-type and metatype
bindings share the outer root and its source span. Independent roots start fresh.
Skipped constructors contribute no type materialization charges.

The ledger enforces revision 1 limits of 1,000,000 steps, 65,536 type nodes
and 1,048,576 constructed aggregate slots.
Charges are atomic and checked for integer overflow. E220 identifies the root and
exhausted counter; a caught failure remains fatal for that root and prevents later
nested evaluation. Root state is cleared on completion or failure.

Evaluated required statements and blocks each add one logical step. Boolean
operators and value reads add one step per evaluated outer expression node.
Parentheses, form checks and skipped operands/bodies add no evaluation charges.
Delegated boolean blocks are charged at block execution, so wrapper paths do not
count them again. Repeated boolean reads are separate steps; retained bootstrap
initializer visits are not copied into the logical ledger.

Required integer evaluation charges literal/name/outer-field reads and arithmetic
nodes in the shared evaluator. Block arithmetic charges its own operators while
delegating leaves and block bodies, avoiding duplicate charges. Unary minus and
an immediately following integer literal each cost one step; the signed-minimum
literal rule is preserved. Type-query operands, eligibility walks and runtime
folding add no integer evaluation charges. Field hints resolve metadata only
through name/import chains, so computed type bases and nested queries do not
execute while inspecting an operand. Unsupported operand hints retain B001
without consuming constructor work or poisoning the enclosing logical budget.
Extents inside an existing required root use the same evaluator and charges.

Scalar and record field reads charge every evaluated projection ancestor and named
root. Record name reads charge one step, including reads of materialized scratch
copies. Available immutable inputs do not replay initializer work in the logical
ledger; retained ancestor errors and bootstrap work checks still apply. Record
copy type construction retains its separate step/type charges. Lookup, grouping,
type-query operands and skipped copies add no record-read charges.

Required records charge one slot per initialized field and unit primary, including
nested records. Materialized copies charge all their slots recursively; repeated
copies charge again. Reading an available record or scalar field allocates no
slots. Type-only list extents do not construct list elements.

Named emissions charge after their value is ready; implicit unit primaries charge
at completion. Composition transfers the slots already charged by its constructed
or copied source into the flattened result, without charging them twice. Added
fields still charge normally. Skipped construction allocates nothing, failed roots
retain consumed prefixes, and independent roots reset the slot counter.

This remains partial accounting. Required list values, other type-expression
dispatch, text, source-helper depth, deferred proof analysis and descriptor
construction remain unimplemented.
Pending queries retain their argument/root budgets as described above.
The lower existing bootstrap limits still fail with B001 first; their counters are
not treated as language work. Logical-limit boundaries are tested internally,
not claimed as source-level E220 qualification. Proof evaluation remains gated.

## Nominal types

Foundation types now belong to the HIR type system. They remain distinct from
records with similar fields and from each other. Normal union construction,
retagging, storage and direct calls preserve the full nominal type.

| Type                     | Private LLVM payload | Size/alignment | Copy | Destruction                       |
| ------------------------ | -------------------- | -------------- | ---- | --------------------------------- |
| memory.Allocator         | ptr                  | 8/8            | Yes  | No                                |
| memory.AllocationFailure | {i32, i64, i64}      | 24/8           | Yes  | No                                |
| strings.Owned            | {ptr, ptr, i64}      | 24/8           | No   | Required; source storage is gated |

These are pinned bootstrap layouts, not public FFI layouts. The string layout
matches the [private descriptor](../../runtime/STRINGS.md); failure facts retain
cause, requested bytes and alignment. Padding is not initialized data. No source
record construction can forge an allocator or failure, and opaque fields are not
exposed by ordinary field projection.

Copyability is separate from destruction: an exclusive reference is move-only but
does not destroy its referent. Records/lists/unions derive destruction from their
owned constituents; references do not inherit their referent's destruction.
The checker rejects source storage requiring drops, and the backend rejects
unscheduled owning storage, results and expressions rather than silently copying
a resource payload. Constructor calls still require the later owning-HIR schedules.

Opaque foundation values have no [ordinary equality](../../docs/reference/types.md#ordinary-operator-domains).
This restriction applies to every constituent of full-shape record, list and
union equality, including empty lists and unions currently holding null. Comparing
references to their storage still compares addresses. Comparing an aggregate to a
compatible scalar still projects its primary. Direct foundation formatting remains
B001 until its library behavior is implemented.

## Static heap values

`memory.heap` now produces an ordinary copyable allocator handle. Bindings have
actual local storage: copying a handle preserves the allocator but creates a
separate binding cell. Mutable bindings, record fields, lists, nullable alternatives
and value-only direct function arguments/results reuse normal value lowering.
Taking a reference to a handle cell does not make that cell static; its original
scope and last-use rules still apply. Returning a reference to a local cell is
E303, and replacing a cell with a live conflicting borrow is E302.

```meowy
memory : @"memory"
debug : @"debug"

copy <memory.Allocator> : (handle <memory.Allocator>) {
    -> handle
}

first : memory.heap
second : copy(first)
debug.print(&first == &second)
```

This prints false because the cells are distinct. The
[heap-handles example](../examples/heap-handles.mwy) also exercises a borrowed list
element and replacement after its last use. Evaluating/copying the handle does
not allocate resource bytes.

The static heap is the only allocator-producing source path. Custom/arena
allocators and non-static allocator origins remain unavailable. Ordinary functions
now apply [allocator return bounds](ALLOCATOR_BOUNDS.md) to active borrow-carrying
inputs; returning the heap does not bypass that public contract. Immutable
records/unions and shared pointee snapshots preserve the constraints. Direct mutable
allocator bindings and fixed records also retain versions through branches and
restarts, including pure record-field writes. Bounded tagged/list/reference-bearing
records and emitted-alias mutation remain B001; existing unbounded static values
keep their normal storage behavior.

## Failure transport and remaining gates

AllocationFailure parameters, locals, references, aggregates and union alternatives
can now be checked and lowered without losing their identity or scalar facts.
Native probes inject failure arguments into source-lowered functions, copy through
a shared borrow and return both present and null alternatives. This validates
transport; it does not add a source error constructor or expose its private fields.
The existing private constructor separately tests actual allocation exhaustion.

AllocationFailure is Copy but [not descriptor-compatible](../../docs/reference/stdlib/errors.md#choose-inline-storage-or-explicit-erasure).
Its small layout must not grant implicit storage as the common error descriptor.
Source error construction, common error predicates/metadata APIs and erasure remain
unimplemented. The source `strings.copy` operation is still gated, as are
strings.Owned storage, views and automatic resource cleanup.

Next implement dynamic allocator/string-view origins and bounded initialized-state
and drop schedules from [OWNING_HIR.md](OWNING_HIR.md), retaining the explicit
[panic outcomes](PANIC_OUTCOMES.md). Prove normal, Leave, Restart and panic cleanup
before enabling owning constructors. Packages, general module graphs, generic
library APIs, source recovery and release qualification remain separate work.
