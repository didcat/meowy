# Repository verification

Run from any working directory by giving the path to the script:

```sh
python3 tools/verify.py
python3 tools/verify.py --editor both
python3 tools/verify.py --compiler
python3 tools/verify.py --runtime
python3 tools/verify.py --all --list
```

The default checks tooling regressions, local documentation links, the existing
[conformance catalog validator](../docs/conformance/README.md), and the existing
[artifact schema validator](../docs/schemas/README.md). It does not compile or
execute meowy source. Python 3.10 or newer, `jsonschema`, and `referencing` are
required. The runner never installs dependencies or fetches documentation links.

`--editor vim`, `--editor nvim`, or `--editor both` runs the existing
[editor regression script](../editor/nvim/README.md#checks) in the selected
installed editors. Missing executables and dependencies fail verification.

`--compiler` runs Cargo formatting, Clippy, Rust and native tests, compiler-harness
tests, a compiler build, and the existing
[compiler conformance harness](../compiler/tests/conformance.py). It requires the
[compiler toolchain](../compiler/README.md#build-and-run). Unsupported cases remain
visible and fail if they were already required by the bootstrap harness.
Cargo receives explicit `x86_64-unknown-linux-gnu` and `compiler/target` paths;
the harness executes that build's binary even when Cargo environment defaults
select a different target or directory.
`--runtime` runs the [native runtime prototypes](../runtime/README.md), their Python
regressions, and debug/release/ASan/UBSan checks, including fatal cleanup, guard-page
and context-switch checks, plus fixed-capacity scheduling and parent-owned child
joins that yield the worker. Stack allocation is bounded and contexts remain on
their worker thread. Explicit capture/result ownership checks cover relocation,
failed admission, panic cleanup and join retries. Explicit scope-close checks cover
nested marks, owned child-result release and retry-safe failure reports. Caller
buffers collect failure details in bounded batches; full buffers leave the next
failed child pending, and retries preserve ticket identity and cumulative counts.
Panic messages own bounded snapshots; checks cover callback/capture destruction,
copy independence, UTF-8 truncation, exact P008 evidence and per-profile storage size.
Automatic cancellation, scope-exit joins and DWARF unwinding are pending.
LeakSanitizer needs an execution environment without ptrace supervision; a blocked
sanitizer check fails visibly. This protocol does not qualify native stack unwinding.
`--all` includes both editors, compiler verification and native runtime checks.

`--strict` with `--compiler` or `--all` requires every reference catalog case to
pass. That gate is expected to fail while language features remain unavailable.
Passing it would still cover only that catalog, not the full v0.0.1 release.

`--list` prints the exact selected commands without executing them. Checks run
from the repository root and stop at the first failure. `--timeout SECONDS`
limits each command (default: 300); timed-out commands and their process group
are terminated. The runner targets the current Linux development host.

`--keep-going` runs every selected check and still exits unsuccessfully if any fail.
The final table shows passed, failed and unrun checks with elapsed times.
`--log-dir build/verification` keeps detailed command output in separate files and
shows concise progress. Relative log paths use the repository root. Failed checks
show their log paths. The table includes library/native outcomes, each Python suite
and its combined total, runtime cases by profile, and documentation/catalog/schema
results. Conformance counts distinguish required passes, unsupported gaps and failures
in debug/release. Ignored, filtered and failed Rust tests and Python outcome details
remain visible.

Counts come from completed harness summaries in the current logs. Missing or interrupted
summaries do not invent counts; the check's exit status still determines its result.
Runtime case counts cover regular cases, with additional subprocess probe results in
the detailed log. Direct runs without `--log-dir` still stream the full command output.
Use `--all --keep-going --log-dir build/verification` for the complete logged run.

## Offline bootstrap bundle

From the repository root, run these targets on a prepared builder.

```sh
make bundle
make check-bundle
```

`make bundle` prints the directory containing `bin/meowy` and
`distribution.json`. It uses a separate Cargo release target directory
and the locked Cargo cache with networking disabled. Set
`BUNDLE_TARGET_DIR` to select the build directory and `BUNDLE_DIR`
for the output parent. The descriptor's SHA-256 names the directory.
Repeated assembly verifies an existing result before reusing it.

The current bootstrap builder uses Arch Linux x86-64, the
[compiler toolchain](../compiler/README.md#build-and-run), `patchelf`,
`ldd`, `pacman` and the installed GNU, Linux and Clang development files.
Cargo needs a populated cache for the locked target dependencies.
The Rust [xtask](../compiler/xtask/main.rs) copies the compiler, Clang,
LLD, Git, non-platform shared libraries, runtime archive, headers and target
link inputs. It stages schemas, tool versions, crate versions and notices
under `share/meowy`. Application linking invokes the bundled LLD with
explicit file paths. The available foundational operations are compiled
into the bootstrap.

`make check-bundle` builds the bundle and verifies its schema, sorted
inventory, byte sizes and hashes. With an empty tool search path after
relocation, it verifies library resolution and runs local and locked
Git projects in both profiles. It compares the generated lock against
an independent calculation and tests [offline updates](../docs/cli/README.md#profiles-targets-and-dependencies)
with and without branch metadata. It changes a startup object only in
the temporary copy and requires E507 before execution. The check runs
locally built tools. A digest alone cannot establish trust in an unknown
executable.

The descriptor records the builder's host profile. A passing check
does not qualify the [minimum target](../docs/reference/target-profile.md),
all optimization modes, remote dependency retrieval, the full standard
library or release packaging. `make install` still installs only the
unbundled compiler.

## Documentation links

```sh
python3 tools/check_links.py
python3 -B -m unittest discover -s tools/tests -p 'test_*.py'
```

The link check covers root Markdown files and Markdown under `docs`, `editor`,
`tools`, `compiler`, and `runtime`, excluding generated `target`, `build`, and `__pycache__`
directories. It validates inline links and images, relative or repository-root
file paths, percent-encoded paths, and Markdown ATX heading fragments, including
duplicate headings. Code fences, inline code, and HTML comments are ignored.
Failures include the source file and line.

This is a check for the repository's current Markdown style. Reference-style
links, Setext headings, raw HTML links or anchors, and fragments in non-Markdown
files are outside its scope. External URLs are skipped without network requests.
