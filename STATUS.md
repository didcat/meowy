# meowy project status

## Active work

Direct comparisons against compatible constants now narrow stable non-null
integer locals on both branches. Nested matchers can establish a range, and
short-circuit operators pass the selected range to their right operand. The
next compiler slice carries those ranges through a compound condition into
its enclosing matcher.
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

`make test LOG_DIR=build/verification-integer-guards` passed all 14 groups.
The suite passed 3,917 library tests, 925 native tests and 86 Python tests. Runtime
debug, release and sanitizer profiles each passed 100 regular cases plus subprocess
probes. In debug and release, 521 required conformance cases passed, 21 pinned
gaps remained and zero cases failed. Two of the gaps track integer guard
proof queries. `make test-strict` requires every case to pass.
