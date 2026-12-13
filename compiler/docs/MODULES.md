# Relative file modules

The driver supports a bounded executable slice of
[the module contract](../../docs/reference/modules-and-ffi.md). Literal imports are
discovered throughout the parsed AST. An immutable, unannotated binding can name
an exact relative `.mwy` module:

```meowy
settings : @"./settings.mwy"
d : @"debug"
d.print(settings.port)
```

```meowy
private : 7
-> port : 8080
-> label : "local"
```

The second file exports only `port` and `label`. Ordinary bindings remain private.
A primary emission exports the module's primary value. Exported data may be
immutable reference-free scalars, records or bounded lists; no mutable descendants,
references, unions, owning values or foundational resource values are enabled.
A module alias is a compile-time identity, so aliasing or importing it again does
not rerun initialization or create another module-storage binding. Reading an
exported Copy value retains normal value-copy semantics.

[Numeric value exports](NUMBERS.md) retain the same visibility, initialization
and facade rules. `module.1` selects export `1`; `module.1.0` then selects its field
`0`. Export names cannot contain dots. Numeric module aliases use ordinary member
selection, including `1.field` and `1.4`, without required grouping.

## Annotated function exports

Named top-level function emissions now export the existing checked function identity:

```meowy
-> increment <int32> : (n <int32>) { -> n + 1 }
```

Parameters and results must be annotated. Missing result/signature annotations
report E214. Definitions can call private helpers and recurse using ordinary
function rules. Imported calls and unannotated aliases reuse the original
function item. Local [callbacks and scalar captures](COMPUTED_TYPES.md#callbacks-and-scalar-captures)
can use these items.

A facade can re-export an existing function under a fresh name with its complete
function-type annotation:

```meowy
ops : @"./ops.mwy"
-> increase <(int32) -> int32> : ops.increment
```

The annotation must match all parameter and result types exactly (E207 otherwise).
An explicitly annotated export can expose a private function whose result was
inferred internally. An existing local name still cannot be redeclared (E203).
Data and function exports share the value namespace; repeated exports and conflicts
introduced by unnamed record emissions report E205. Unreachable data emissions
retain their existing behavior. Function equality remains E222. The
checker retains the direct call target through typed re-exports. A full
pointer annotation erases the function item's purity proof.

Only unconditional top-level function exports are supported. Nested or matcher-arm
exports remain gated. Private helper names are not visible through an import.
Calls retain existing argument checking, exclusive permissions, all-input returned
reference bounds and local-storage escape checks. A function may return a borrow
of its input; exporting a function does not export a borrow of module storage.
Runtime module-data captures and package policy remain separate.

The [facade example](../examples/function-modules/main.mwy) mixes data exports,
recursive functions and shared/exclusive calls. It prints ops, api, main, 1, 7, 4,
10, demonstrating dependency initialization before calls. Imported function panics
retain the callee's file and local span, including through facade aliases.

## Exported type aliases

`-> <Name> :` declares a top-level exported alias in the separate type namespace:

```meowy
-> <Point> : <{ x <int32>; y <int32> }>
```

Importers use `<geometry.Point>` in type positions. A facade can re-export the
same type with `-> <Point> : <geometry.Point>`. Private aliases can define the underlying
type without making their private names visible. Missing or private imported type
names report E202; type declarations do not create values in the value namespace.
A type alias and a value export may intentionally use the same name.

An exported structural alias keeps its type parameters across imports.
For example, a facade can declare `-> <Row<:V>> : <types.Entry<V>>`.
The importer supplies `V`, while free type names in `Entry` resolve where
`Entry` was defined. The [facade case](../../docs/conformance/sources/modules/generic_alias/main.mwy)
uses both aliases and initializes the defining file once.

Aliases remain transparent: record field order is normalized, permissions remain
part of the type, and aliases of one primitive/record type remain interchangeable.
Existing nominal foundation types retain their original identity; exporting an alias
does not make them constructible as lookalike records. No wrapper or layout change
is introduced. Supported callable-signature aliases can annotate function
re-exports and immutable local pointers. Dynamic selection and storing
function pointers inside aggregates remain unsupported.

Existing computed type values still work, for example
`token : <geometry.Point>; -> <PublicPoint> : token`. Qualified type references use the
angle-bracket type context. [Straight-line computed type blocks](COMPUTED_TYPES.md)
can also construct an exported alias using local type bindings and a primary emission.
Named immutable type values also support `-> token <Type> : <geometry.Point>`.
Importers use `<(module.token)>`; facades require an explicit
`-> token <Type> : source.token`. These exports create no runtime field and are not
forwarded by `-> source`. See [named type-value exports](COMPUTED_TYPES.md#named-type-value-exports).
General helper evaluation remains unsupported. Type lookup and copied signatures
charge the existing proof budget.

Duplicate type bindings, including attempts to redeclare a private alias under the
same name, report E203. Exported names must be unqualified. Nested, conditional and
labeled type exports remain gated. Types may be used in function signatures/bodies
without granting runtime access to module data. Reference, mutability and ownership
rules remain those of the underlying type; borrowed module values and unsupported
owning storage remain unavailable.

Standalone docs attach to the exported alias as a type declaration, keep its checked
signature and enforce the existing required-doc policy. Ordinary graph compilation
also checks documented aliases in their file scopes. The
[typed geometry facade](../examples/type-modules/main.mwy) demonstrates exported records,
data and functions and prints geometry, 10, 0.

## Documentation in source graphs

Ordinary `check`, `build` and `run` validate documentation in every loaded file,
including dependencies imported only by unused functions or inactive branches.
Each model uses its own source snapshot and lexical scope. Module links resolve
at the end of that file; function docs can link parameters but not body locals.
Attachment, normalized Unicode/CRLF maps, checked signatures and E801-E803 retain
file-local diagnostics. Documentation analysis keeps the existing per-file budgets.

Links such as `[[counter.inc]]`, `[[counter.defaults.start]]` and
`[[<counter.Count>]]` follow the actual exported value/type namespaces, including
facade aliases. Private or missing members fail with E802. For multi-file checking,
explicit exports and their exposed members/parameters are public; ordinary bindings
and type aliases remain private. Public docs cannot expose private local targets.
Cross-file link checking does not create public index identities or rendered URLs.

The [documented facade example](../examples/documented-modules/main.mwy) prints
`counter initialized` once, then `8`, in both profiles. Documentation does not run
initializers during checking/building or execute embedded examples. Ordinary compile
checks example metadata; standalone `doc check`/`doc build` retain their separate
example checking and explicit execution policy.

`doc check` and `doc build` still reject relative file imports with B001. Multi-file
site generation, public coverage/index publication and example graph resolution
remain separate work. The existing single-file public-coverage policy is unchanged.

## Resolution and initialization

Relative paths resolve from the importing file, with exact extensions and `/`
separators. Canonical filesystem paths, including symlinks, identify each module
within this standalone context. Repeated imports and diamonds share one snapshot
and initializer. Each source is parsed separately; source text is not concatenated.
The graph's dependency order assembles isolated AST blocks and internal bindings,
then passes the complete program through the existing checker, ownership passes
and backend. Private lexical scopes remain separate.

Discovery visits statement, expression and type operands, including function bodies,
matcher branches, list/index expressions, annotations and string interpolation.
Comments and ordinary string text are not imports. Import sites are ordered by
source position, independent of AST traversal order. Inactive branches and unused
functions still contribute dependencies: this is a static graph, not lazy loading.

Dependencies initialize before their importer, with siblings visited in source
order, even when an import appears after an ordinary statement. All dependencies
initialize before the entry body. Cycles report E502 with the ordered path chain
and closing import site; nested or inactive imports cannot hide a cycle. Missing
files, directories and malformed relative paths report E501, including imports in
unused code. The compiler uses exact files and the importing module's
project settings. It never guesses an extension or searches the current
working directory.

A function-local import binds a compile-time module identity. Exported functions
and type names are available there without capturing the module's runtime storage.
Private members, runtime module-data captures and references to module storage keep
their existing gates. Inline imports can select supported members directly, such
as `(@"./ops.mwy").increment(7)`. Discovery does not make unsupported type evaluation
or mutable/annotated module-identity bindings valid.

The [scoped-import example](../examples/scoped-imports/main.mwy) prints side, ops,
entry, 8, again 9. It demonstrates initialization from an unused function and an
inactive branch, function-local type/call use and repeated inline imports.

Initializer failure stops startup before dependent/entry effects. Export restrictions
avoid claiming module resource cleanup or borrowed static exports. The
[diamond example](../examples/modules/main.mwy) prints shared, left, right, entry, 17;
the shared module initializes once in both profiles.

## Required initializer inputs

Eligible immutable named data exports can supply computed-type scratch and extents.
Public field lookup retains the original checked initializer identity, exact integer
widths and complete record ancestor evidence through copies, projections and re-exports.
Private dependencies stay private. Unrelated module effects do not disqualify a pure
export, but effects within its initializer do. Check/build never execute initialization;
ordinary startup ordering, definite initialization and runtime capture gates remain.
Scalar integer modules additionally expose eligible direct primary emissions as
required inputs through the module name. Aliases, arithmetic copies and primary/named
re-exports retain their original emission evidence. Runtime HIR and constant folding
remain unchanged. Modules with named fields also supply direct integer primaries
through arithmetic and integer-annotated required scratch. Ordinary aliases and type
queries preserve their complete record type; named initializer effects remain separate
from primary eligibility. Direct top-level compositions such as `-> source` preserve
each eligible runtime export's original evidence through facade chains. Each hop
adds retained work; projected records keep complete ancestor evidence. Function/type
exports still require explicit re-exports. Whole-module record inputs and conditional
export inputs remain separate.

Eligible named boolean exports, boolean record leaves and direct boolean primaries
can supply predicates in ordinary scalar/record initializers. Boolean operations
project a mixed module's primary; identity aliases and type queries keep its named
fields. Copies and facade forwarding retain values, failures and evaluation work.
Required boolean scratch supports these inputs, including across function scopes.
Mixed-module primaries need a boolean annotation; ordinary runtime module-data
captures remain unavailable. Eligible named record exports can also be materialized
as required record scratch; ancestor errors/work are checked before aliases or field
reads reuse that value. Whole-module namespaces retain their gate.
See [the supported input rules](COMPUTED_TYPES.md#imported-immutable-inputs).

## Source identity and output protection

Every file retains its original bytes and a disjoint range of internal span offsets.
Lexer/parser errors and semantic errors are mapped to the originating canonical
file, local byte range, line and column. Interpolation and Unicode spans retain the
same mapping. Existing one-file library compilation remains available without a
filesystem context. The driver snapshots inputs before checking; build/IR outputs
cannot replace any loaded source, including a canonicalized alias.

Multi-file native P001/P002/P003/P006 failures use the canonical source file and
local half-open byte range, including failures in module initializers or the entry:

```text
panic[P001]: index 2 is outside initialized length 1 at "/src/value.mwy" bytes 20..29
```

File labels are quoted; quotes, backslashes and control bytes are escaped while
UTF-8 names remain readable. Labels are embedded in the executable, deduplicated
per source, and require no runtime filesystem access. One-file programs retain the
existing `at bytes START..END` format. Initializer failure still prevents dependent
and entry effects. Nested failures retain the actual failing site, and copied panic
evidence carries the label into the existing cleanup-failure report.

The backend accepts an optional source-range table. It requires ordered disjoint
ranges, at most 64 labels and 1 MiB of total label bytes; every mapped runtime site
must fit within one range. Invalid tables/sites fail lowering instead of guessing
a file. Compiler diagnostics keep their existing file/line/column mapping. This
is a private bootstrap diagnostic format, not public replay/source-map artifacts
or complete native stack diagnostics.

## Limits and remaining gates

Graphs are bounded to 64 files, 32 active dependency levels, 4096 import edges,
4 MiB per source and 16 MiB of snapshot span space. Discovery additionally allows
at most 262144 queued AST nodes per file and rejects duplicate import source sites.
A budget failure returns no partial discovery result. Export shapes reuse the bounded
256-part/32-level reference-free shape check. Existing parser, type and ownership
budgets still apply. Exhaustion reports B001; it never admits an incomplete graph.

`--standalone` bypasses ancestor configuration. Standalone relative imports
cannot enter a different manifest context or load `mod.mwy` as executable
source.

Mutable or annotated module-identity bindings, references to module storage,
runtime module-data values in function bodies remain B001.
Copying an exported value into a local uses ordinary local borrowing/mutation rules.

Graph/checker and native groups cover canonical diamonds/symlinks, relative
resolution, snapshots and limits, compiler error spans, privacy/export boundaries,
initialization order/failure, and source-output protection. Function-export groups
also cover exact signatures, canonical call IDs, namespace collisions, recursion,
all-input borrow bounds, exclusive arguments and callee panic attribution. Type-export
groups cover separate namespaces, transparent/nominal identity, callable aliases,
privacy, permissions, documentation roles and the typed facade. Native
execution runs in debug and release. Runtime-site groups additionally cover all
four panic codes, legacy output, escaped names, retained causes, nested failures,
source-range validation and evaluation order. The full compiler-gate result is recorded in
[STATUS.md](../STATUS.md); this is not complete language or distribution qualification.

## Local projects

Run `meowy check`, `meowy build` or `meowy run` inside a project. The nearest
`mod.mwy` supplies `build.entry`. An explicit file selects its own project
and overrides only the entry. `--profile` and `--target` override their
respective settings. A project with no entry needs an explicit file.
Both profiles accept a null or int32 application result. Normal completion
returns that status. Panic still stops startup or execution with status 1.

The [sample manifest](../../docs/guide/mod.sample.mwy) demonstrates a local
directory alias and public facade. The compiler checks the facade separately.
An import used only in that facade does not run when the entry starts.
A named module export retains its data, public types and callable identities.
For example, if `api` exports a module named `data`, both `api.data.next(4)`
and `<api.data.Item>` can use its public definitions.

Aliases resolve from the declaring manifest. Their exact file suffixes stay
inside the mapped directory after normalization and symlink resolution.
An external alias uses the declaring project's aliases. An alias and a
relative import of the same file share initialization. Missing imports use
E501, imports of the selected entry use E506 and conflicts with foundational
names use E508.

Manifest evaluation supports immutable scalar, record and list inputs.
The compiler validates build, test, editor and gatostyle settings. Tool
configuration validation alone does not implement the corresponding tools.
Unproven calls, executor setup, explicit optimization and link policies
and nonempty native inputs in selected packages still report B001.
Missing remote selections use E503.
[Offline dependencies](#offline-dependencies) use the root lock.

## Manifest values in exports

An export block can read earlier immutable manifest bindings. Their names
stay private unless the block exports them. A declaration inside the block
shadows an outer binding only after its initializer. The same scope applies
to numeric names and to values used in type declarations.

```meowy
width <uint8> : 3
values : [2, 5, 8]

-> export : {
    -> <Row> : <int32[width]>
    -> data : values
    -> last : values[values.size()]
    -> add <uint8> : (value <uint8>) {
        -> value + width
    }
}
```

The importer sees `Row`, `data`, `last` and `add`. The
[scope example](../../docs/conformance/sources/projects/manifest_scope/main.mwy)
exercises this through a [path dependency](../../docs/conformance/sources/projects/manifest_scope/settings/mod.mwy).
Records and lists preserve their immutable values. The bootstrap bounds
construction of exported aggregates to 32 nested levels and 65,536 slots.
Ordinary module and ownership limits also apply.

Configuration expressions support scalar annotations, checked integer
arithmetic, floating arithmetic at the declared width, comparisons,
boolean operators, one-based list indexing and `size()` on lists and
strings. Sizes have type `usize`. String sizes count UTF-8 bytes.
[Skipped operands](../../docs/conformance/sources/projects/manifest_operators/data/mod.mwy)
still undergo name, type and effect checks. Manifest evaluation never
runs application initializers. A forbidden effect reports E505, including
a [transitive call in a skipped operand](../../docs/conformance/sources/projects/manifest_effect/mod.mwy).

## Manifest helpers

A pure helper in `mod.mwy` can compute settings, dependency paths or
exported values. It reads immutable bindings visible at its declaration.
An exported function can call the same private helper at runtime.

```meowy
base <uint8> : 3
inc <uint8> : (value <uint8>) { -> value + base }
twice <uint8> : (n <uint8>) { -> inc(inc(n)) }

-> export : {
    -> initial : twice(4)
    -> run <uint8> : (n <uint8>) { -> twice(n) }
}
```

The compiler computes `initial` as 10 during manifest evaluation.
Calling `run(5)` produces 11. An importer cannot call `inc` or `twice`
directly. The [example project](../../docs/conformance/sources/projects/manifest_helpers/main.mwy)
also uses helpers to [select an entry and dependency](../../docs/conformance/sources/projects/manifest_helpers/mod.mwy)
and to [read a list inside a record](../../docs/conformance/sources/projects/manifest_helpers/settings/mod.mwy).

The bootstrap supports typed scalars, immutable named fields and
fixed-capacity lists. Helpers can use local scratch, matcher arms,
named `leave()` and `restart()`, aliases and recursive calls. Configuration
cannot retain mutable fields. Helper arguments that depend on unresolved
application values, records with a non-null primary, references, resources
and proof queries remain unsupported in manifest evaluation.

Calls share the manifest's [evaluation budgets](../../docs/reference/compile-time.md#evaluation-budgets).
[Exceeding 256 active calls](../../docs/conformance/sources/projects/manifest_depth/mod.mwy)
reports E220. The compiler checks effects even in unused helper bodies.
For example, [reading a clock](../../docs/conformance/sources/projects/manifest_io/mod.mwy)
reports E505.

## Path packages

A dependency declared with `path` selects the package in that directory.
A bare import uses the package's public `export` block. For example, run
`meowy run main.mwy` in a copy of the [geometry fixture](../../docs/conformance/sources/projects/path/main.mwy)
with its [root manifest](../../docs/conformance/sources/projects/path/mod.mwy),
[package manifest](../../docs/conformance/sources/projects/path/geometry/mod.mwy)
and [source module](../../docs/conformance/sources/projects/path/geometry/src/ops.mwy).
It prints `geometry` once and then `7`.

Each dependency has its own aliases and public interface. Importing a
package does not expose its internal paths. The application chooses the
build policy. The dependency's settings are validated, its own lock is
ignored and its entry cannot be imported. Transitive remote requirements
belong to the root lock.

Two edges selecting one canonical package share its module instances.
A source outside a project can be used through an alias. When two packages
select that same file, each instance uses the owning package's aliases.
The loader bounds declaration graphs to 64 packages, 32 active levels,
4096 edges and 16 MiB of manifest input.

## Lock and distribution identity

The root `mod.lock` is optional for a graph of local packages. If present,
it must be a regular file using the [schema 1 format](../../docs/reference/artifact-formats.md#lockfiles).
The compiler validates package IDs, request origins, sorted keys, fetch
sources, exact selectors and matching revision digests. Invalid records,
unknown local origins and missing or conflicting selections use E503.
The bootstrap currently limits a lock to 16 MiB.

`meowy --version` prints the release and SHA-256 identity to compare with
the lock. A [bundled compiler](../../tools/README.md#offline-bootstrap-bundle)
uses the exact bytes of its verified descriptor. An unbundled compiler
computes a development descriptor from its own executable, embedded
runtime, host tools, libraries and link inputs. The identities can differ
even with the same release label. A lock mismatch is E507.

The compiler rechecks local source, manifest and lock snapshots before
checking the application. Only declared imports enter the execution
graph. An unused lock entry cannot introduce a module.

## Offline dependencies

Run dependency commands in the project directory or a subdirectory.
The nearest `mod.mwy` supplies the imports. No application entry is
required. The bootstrap reads a local Git store even when `--offline`
is omitted. HTTPS retrieval is still pending.

### Prepare the store

Each [canonical source URL](../../docs/reference/packages-and-builds.md#sources-revisions-and-identities)
maps to a self-contained bare SHA-1 repository under
`$XDG_CACHE_HOME/meowy/git`. If the cache root is unset or relative,
the compiler uses `$HOME/.cache`. The directory name is the lowercase
hexadecimal SHA-256 of the URL bytes without a trailing newline.

For example, given a trusted local copy of the geometry repository,
populate an empty cache entry from its branches and tags.

```sh
url=https://example.com/geometry.git
key=$(printf %s "$url" | sha256sum | cut -d ' ' -f 1)
case ${XDG_CACHE_HOME:-} in
    /*) store=$XDG_CACHE_HOME/meowy/git ;;
    *)  store=$HOME/.cache/meowy/git ;;
esac
mkdir -p "$store"
git clone --bare --no-local ./geometry "$store/$key"
```

Use absolute cache paths. Keep the exact commit, its complete tree
and any required `refs/heads/NAME` or `refs/tags/NAME` available.
The compiler peels annotated tags to a commit. The object store
cannot depend on alternates or a lazy fetch.

### Select revisions

```sh
meowy deps resolve --offline
meowy deps update geometry --offline
meowy deps update --offline
meowy check --offline
```

- `resolve` keeps matching pins, fills missing requests and removes
  unreachable ones. Changing a selector requires an explicit update.
- `update geometry` selects that root remote dependency again and
  updates requests reached only through it. Shared requests stay pinned.
- `update` selects all remote requests, including those declared by
  local path packages. Only this form can adopt a new distribution.
- `check`, `build` and `run` read the root lock without rewriting it.

The compiler checks Git object IDs and the [whole-tree digest](../../docs/reference/packages-and-builds.md#content-verification),
including tracked files that the application never imports. Missing
objects or selector metadata produce E501. An identity or digest
mismatch produces E504. Dependency commands check the manifests and
public facades without running initializers. They report selection
changes and replace `mod.lock` atomically after rechecking the inputs.

The bootstrap limits each Git reader to 256 MiB of raw object data,
a tag chain to 32 objects including the commit, and a tree to 65,536
entries and 16 MiB of combined path bytes. Exceeding a limit reports
B001. Schema 1 requires remote request aliases to match
`[A-Za-z_][A-Za-z0-9_]*`. Digit-leading local names remain available.
