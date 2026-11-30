# meowy project status

## Active work

The compiler tracks the primary saved by an immutable record used as a dispatch
receiver. Copies, scalar conversions and nested `$` reads retain that value after
the original local changes. The next slice covers direct scalar and nullable
dispatch results for primitive receivers. [Compiler handoff](compiler/STATUS.md#next-steps)

## Project handoff

| Area | Current state and outstanding work |
| --- | --- |
| Compiler | The bootstrap builds native Linux x86-64 programs. Scalar storage, immutable record primaries and dispatch receiver histories have structural tests. Executable proof queries and transitive proof-dependency checks remain open. |
| Documentation tools | Checked links, signatures, examples and file graphs are supported. Multi-file documentation commands and indexes remain open. |
| Editors | Vim and Neovim cover numeric names, explicit ascriptions, dispatch receivers and task-group syntax. Task-group execution is pending. |
| Standard library | Integer bit functions and the numeric, boolean and null forms of `core.literal` execute. Proof queries and Net/HTTP need further compiler and library work. |
| Runtime and release | Runtime checks cover cleanup, contexts and scheduling. Deferred-action lowering, minimum-platform testing and distribution qualification remain open. |

The full v0.0.1 release and human acceptance of the scalar analysis remain open.
The [implementation plan](COMPILER.md) and [language reference index](docs/README.md)
define the remaining scope.

## Verification

`make test LOG_DIR=build/verification-immutable-record-receivers-final` passed all 14 groups.
The suite passed 3,836 library tests, 925 native tests and 86 Python tests. Runtime
debug, release and sanitizer profiles each passed 100 regular cases plus subprocess
probes. In debug and release, 503 required conformance cases passed, 19 pinned
gaps remained and zero cases failed. `make test-strict` requires every case to pass.
