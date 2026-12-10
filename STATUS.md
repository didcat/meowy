# meowy project status

## Active work

The scalar analysis tracks equality for booleans, integers and their nullable
forms. Non-null integers also support all four ordering comparisons. Guards use
the resulting booleans to select reachable branches. The next slice narrows a
stable integer's domain when a guard compares it with a compatible constant.
[Compiler handoff](compiler/STATUS.md#next-steps)

## Project handoff

| Area | Current state and outstanding work |
| --- | --- |
| Compiler | The bootstrap builds native Linux x86-64 programs. Structural tests cover scalar storage, immutable record primaries, nullable call results, saved dispatch receivers, boolean equality and integer comparisons. Executable proof queries and transitive proof-dependency checks remain open. |
| Documentation tools | Checked links, signatures, examples and file graphs are supported. Multi-file documentation commands and indexes remain open. |
| Editors | Vim and Neovim cover numeric names, explicit ascriptions, dispatch receivers and task-group syntax. Task-group execution is pending. |
| Standard library | Integer bit functions and the numeric, boolean and null forms of `core.literal` execute. Proof queries and Net/HTTP need further compiler and library work. |
| Runtime and release | Runtime checks cover cleanup, contexts and scheduling. Deferred-action lowering, minimum-platform testing and distribution qualification remain open. |

The full v0.0.1 release and human acceptance of the scalar analysis remain open.
The [implementation plan](COMPILER.md) and [language reference index](docs/README.md)
define the remaining scope.

## Verification

`make test LOG_DIR=build/verification-integer-ordering` passed all 14 groups.
The suite passed 3,906 library tests, 925 native tests and 86 Python tests. Runtime
debug, release and sanitizer profiles each passed 100 regular cases plus subprocess
probes. In debug and release, 520 required conformance cases passed, 19 pinned
gaps remained and zero cases failed. `make test-strict` requires every case to pass.
