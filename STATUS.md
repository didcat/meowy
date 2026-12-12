# meowy project status

[Project roadmap](ROADMAP.md)

## Active work

The compiler and CLI are adding path dependencies and package contexts
to [local projects](compiler/docs/MODULES.md#local-projects), followed by
root lock selection and content verification.
[Compiler handoff](compiler/STATUS.md#next-steps)

The target is at least 80% of the full v0.0.1 scope, including libraries,
tools and distribution. The roadmap has no official weighting. For a stable
progress estimate, average the completed fractions of its eight areas using
the original milestones below. Subdividing an item earns no extra credit.

| Bootstrap | Scalar and proof | Ownership | Tasks | Modules | Library | Tools | Release |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 4/5 | 17/21 | 4/7 | 1/5 | 1/4 | 2/11 | 4/8 | 0/5 |

This gives 41.4% by milestone, including bounded bootstrap results. The
release gates and human review remain open.

## Project handoff

| Area | Current state and outstanding work |
| --- | --- |
| Compiler | The bootstrap builds native Linux x86-64 programs. Type constructors, structural aliases, direct generics, closed callback signatures and read-only scalar captures execute. Scalar checks cover storage, projections, guards, integer arithmetic and inline literal widths. Executable proof queries and transitive proof-dependency checks remain open. |
| Projects | The CLI selects entries and profiles and checks local aliases and root facades. The manifest evaluator supports immutable settings. Package contexts, general evaluation, locks and content verification remain open. |
| Documentation tools | Checked links, signatures, examples and file graphs are supported. Multi-file documentation commands and indexes remain open. |
| Editors | Vim and Neovim cover numeric names, explicit ascriptions, dispatch receivers and task-group syntax. Task-group execution is pending. |
| Standard library | Bitwise logic, checked shifts and the numeric, boolean and null forms of `core.literal` execute. Generic constraints recognize `memory.Copy`, `tasks.Send` and `tasks.Sync`. Proof queries and Net/HTTP need further compiler and library work. |
| Runtime and release | Runtime checks cover cleanup, contexts and scheduling. Deferred-action lowering, minimum-platform testing and distribution qualification remain open. |

Human review of scalar analysis, generics, captures and local projects
remains open. The full v0.0.1 release is unqualified.
The [implementation plan](COMPILER.md) and [language reference index](docs/README.md)
define the remaining scope.

## Verification

`make test LOG_DIR=build/verification-local-projects` passed all
14 groups on LLVM 23.1.7. It passed 4,228 library tests, 964 native tests and 86
Python tests.
The runtime passed 100 regular cases plus subprocess probes in each of debug,
release and sanitizer builds. In debug and release, 627 required conformance
cases passed, 12 pinned gaps remained and zero failed. Two gaps track integer
guard proof queries.
