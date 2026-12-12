# meowy project status

[Project roadmap](ROADMAP.md)

## Active work

Projected checked integer multiplication is active. Its completion criteria
and plan are in the [compiler handoff](compiler/STATUS.md#projected-checked-integer-multiplication).

## Project handoff

| Area | Current state and outstanding work |
| --- | --- |
| Compiler | The bootstrap builds native Linux x86-64 programs. Structural tests cover scalar storage, immutable record primaries, nullable call results, saved dispatch receivers, boolean equality, integer guard refinement, direct checked integer arithmetic and projected checked `+` and `-`. Executable proof queries and transitive proof-dependency checks remain open. |
| Documentation tools | Checked links, signatures, examples and file graphs are supported. Multi-file documentation commands and indexes remain open. |
| Editors | Vim and Neovim cover numeric names, explicit ascriptions, dispatch receivers and task-group syntax. Task-group execution is pending. |
| Standard library | Integer bit functions and the numeric, boolean and null forms of `core.literal` execute. Proof queries and Net/HTTP need further compiler and library work. |
| Runtime and release | Runtime checks cover cleanup, contexts and scheduling. Deferred-action lowering, minimum-platform testing and distribution qualification remain open. |

The full v0.0.1 release and human acceptance of the scalar analysis remain open.
The [implementation plan](COMPILER.md) and [language reference index](docs/README.md)
define the remaining scope.

## Verification

`make test LOG_DIR=build/verification-projected-checked-subtraction` passed all
14 groups on LLVM 23.1.7. It passed 4,074 library tests, 925 native tests and 86
Python tests.
The runtime passed 100 regular cases plus subprocess probes in each of debug,
release and sanitizer builds. In debug and release, 546 required conformance
cases passed, 21 pinned gaps remained and zero failed. Two gaps track integer
guard proof queries.
