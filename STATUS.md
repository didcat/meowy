# meowy project status

[Project roadmap](ROADMAP.md)

## Active work

The [offline dependency](compiler/docs/MODULES.md#offline-dependencies)
commands resolve verified Git content, preserve shared requests during
named updates and replace the root lock only after graph checks.
Package exports can read preceding [immutable manifest bindings](compiler/docs/MODULES.md#manifest-values-in-exports).
[Pure manifest helpers](compiler/docs/MODULES.md#manifest-helpers) compute
settings, dependency paths and exported constants. Exported functions
can also call private helpers at runtime. HTTPS retrieval and general
manifest evaluation remain open.
[Compiler handoff](compiler/STATUS.md#next-steps)

The target is at least 80% of the full v0.0.1 scope, including libraries,
tools and distribution. The roadmap has no official weighting. For a stable
progress estimate, average the completed fractions of its eight areas using
the original milestones at `74cb86b7`. Subdividing an item earns no extra credit.

| Bootstrap | Scalar and proof | Ownership | Tasks | Modules | Library | Tools | Release |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 4/5 | 17/21 | 4/7 | 1/5 | 1/4 | 2/11 | 4/8 | 0/5 |

This gives 41.4% by milestone, including bounded bootstrap results. The
release gates and human review remain open.

## Distribution work

Two earlier clean [bootstrap builds](tools/README.md#offline-bootstrap-bundle)
matched all 1,975 files, modes and descriptor bytes across separate source
directories. The relocated tools resolved, updated and ran locked Git
projects with an empty tool search path. Missing branch metadata and a
changed startup object failed as expected. The builder uses glibc 2.44.
Debug and release application probes required GLIBC_2.34 and the compiler
references GLIBC_2.39. Minimum kernel 5.4 and glibc 2.31 support remains open.

## Project handoff

| Area | Current state and outstanding work |
| --- | --- |
| Compiler | The bootstrap builds native Linux x86-64 programs. Type constructors, structural aliases, direct generics, closed callback signatures and read-only scalar captures execute. Scalar checks cover storage, projections, guards, integer arithmetic and inline literal widths. Executable proof queries and transitive proof-dependency checks remain open. |
| Projects | The CLI checks local settings, path packages, verified Git trees, schema 1 locks and distribution identity. Offline dependency commands need a prepared bare Git store. Schema 1 cannot encode digit-leading remote aliases. |
| Documentation tools | Checked links, signatures, examples and file graphs are supported. Multi-file documentation commands and indexes remain open. |
| Editors | Vim and Neovim cover numeric names, explicit ascriptions, dispatch receivers and task-group syntax. Task-group execution is pending. |
| Standard library | Bitwise logic, checked shifts and the numeric, boolean and null forms of `core.literal` execute. Generic constraints recognize `memory.Copy`, `tasks.Send` and `tasks.Sync`. Proof queries and Net/HTTP need further compiler and library work. |
| Runtime and release | Runtime checks cover cleanup, contexts and scheduling. Deferred-action lowering, minimum-platform testing and distribution qualification remain open. |

Human review of scalar analysis, generics, captures, manifest inputs and
helpers, package resolution, lock updates and bootstrap assembly remains
open. The full v0.0.1 release is unqualified.
The [implementation plan](COMPILER.md) and [language reference index](docs/README.md)
define the remaining scope.

## Verification

`make check-bundle` and all 14 groups of
`make test LOG_DIR=build/verification-manifest-helpers` passed on
LLVM 23.1.7, covering 4,278 library tests, four xtask tests, 1,013 native
tests and 93 Python tests.
The runtime passed 100 regular cases plus subprocess probes in each of debug,
release and sanitizer builds. In debug and release, 649 required conformance
cases passed, 12 pinned gaps matched their expected B001 blockers
and zero failed. The gaps cover proof queries, slices, borrowing and FFI.
The bundled compiler also passed all four manifest helper cases in
both profiles.
