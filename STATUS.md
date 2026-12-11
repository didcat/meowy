# meowy project status

## Active work

Enclosing matchers join the integer facts from the short-circuit paths that
produce an outcome. Sparse sets and right-hand writes survive the join where
qualified. The next slice refines a stable boolean read at the end of the
evaluated path.
[Compiler handoff](compiler/STATUS.md#next-steps)

## Project handoff

| Area | Current state and outstanding work |
| --- | --- |
| Compiler | The bootstrap builds native Linux x86-64 programs. Structural tests cover scalar storage, immutable record primaries, nullable call results, saved dispatch receivers, boolean equality and integer guard refinement. Executable proof queries and transitive proof-dependency checks remain open. |
| Documentation tools | Checked links, signatures, examples and file graphs are supported. Multi-file documentation commands and indexes remain open. |
| Editors | Vim and Neovim cover numeric names, explicit ascriptions, dispatch receivers and task-group syntax. Task-group execution is pending. |
| Standard library | Integer bit functions and the numeric, boolean and null forms of `core.literal` execute. Proof queries and Net/HTTP need further compiler and library work. |
| Runtime and release | Runtime checks cover cleanup, contexts and scheduling. Deferred-action lowering, minimum-platform testing and distribution qualification remain open. |

The full v0.0.1 release and human acceptance of the scalar analysis remain open.
The [implementation plan](COMPILER.md) and [language reference index](docs/README.md)
define the remaining scope.

## Verification

`make test LOG_DIR=build/verification-guard-alternatives` passed all 14 groups.
It passed 3,929 library tests, 925 native tests and 86 Python tests. The runtime
passed 100 regular cases plus subprocess probes in each of debug, release and
sanitizer builds. In debug and release, 523 required conformance cases passed,
21 pinned gaps remained and zero failed. Two gaps track integer guard proof
queries.
