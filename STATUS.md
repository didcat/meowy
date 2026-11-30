# meowy project status

## Active work

The compiler is extending scalar value tracking through a nullable conversion of a
record's primary. A typed binding or argument should keep the saved value and its
origin even if the original binding changes. The compiler handoff owns the
implementation plan, regression cases and current progress.
[Compiler next steps](compiler/STATUS.md#next-steps)

## Project handoff

| Area | Current state and outstanding work |
| --- | --- |
| Compiler | The bootstrap builds native Linux x86-64 programs. Scalar storage, eligible immutable record primaries and projected Forward results have structural coverage. Proof outcomes and transitive proof-dependency checks remain open. |
| Documentation tools | Checked links, signatures, examples and file graphs are supported. Multi-file documentation commands and indexes remain open. |
| Editors | Vim and Neovim cover numeric names, explicit ascriptions, dispatch receivers and task-group syntax. Task-group execution is still pending. |
| Standard library | Integer bit functions and the numeric, boolean and null forms of `core.literal` execute. Proof queries and Net/HTTP still need compiler and library work. |
| Runtime and release | Runtime checks cover cleanup, contexts and scheduling. Deferred-action lowering, minimum-platform testing and distribution qualification remain open. |

The full v0.0.1 release and human acceptance of the scalar analysis remain open.
The [implementation plan](COMPILER.md) and
[language reference index](docs/README.md) define the remaining scope.

## Verification

Run `make test` for the full repository gate and `make test-strict` to require
every source case to pass. The last completed gate, for projected Forward results,
passed all 14 groups with 3,797 library tests, 925 native tests and 86 Python tests.
In debug and release, 501 required conformance cases passed, 19 pinned gaps
remained and zero cases failed. Runtime debug, release and sanitizer profiles each
passed 100 regular cases plus subprocess probes. Logs are in
`build/verification-projected-forward/`. Projected nullable conversions still need
their own full gate.
