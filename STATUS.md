# meowy project status

[Project roadmap](ROADMAP.md)

## Active work

Direct checked integer subtraction is the active compiler slice. Its completion
criteria are in the [compiler handoff](compiler/STATUS.md#next-steps).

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

`make test LOG_DIR=build/verification-direct-checked-addition` passed all 14
groups. It passed 4,018 library tests, 925 native tests and 86 Python tests.
The runtime passed 100 regular cases plus subprocess probes in each of debug,
release and sanitizer builds. In debug and release, 535 required conformance
cases passed, 21 pinned gaps remained and zero failed. Two gaps track integer
guard proof queries.

`python3 -B tools/verify.py --keep-going` passed all four documentation and
tooling checks for the roadmap and maintenance rules.
