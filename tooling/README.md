# Native build tools

Run from the repository root with Rust 1.88 or later. After fetching the locked
build dependencies once, the test suite uses only synthetic archives.

```sh
cargo fetch --manifest-path tooling/Cargo.toml --locked
cargo test --manifest-path tooling/Cargo.toml --locked --offline
```

`source TARGET` prints the release URL without fetching it. For an independently
obtained pinned input use the following offline staging command.

```sh
cargo run --manifest-path tooling/Cargo.toml --locked --offline -- stage TARGET ARCHIVE NEW_DIRECTORY
```

## Dependency review

This separate, unpublished Cargo package keeps all archive readers and writers
out of the app and its license inventory. The lock targets Rust 1.88.
ZIP 9.7.3 uses just stored and DEFLATE entries, with flate2 1.1.11 and its
Rust backend. tar 0.4.47 disables xattrs. No general extraction, subprocess
decompressors, encryption, privilege preservation or filesystem links are
needed. Archive parsers are sensitive build inputs. Recheck advisories, limits,
link fixtures, MSRV and the lock on upgrades. SHA-1 0.10.6 only reproduces
the existing upstream Git blob IDs for LF-normalized notices. SHA-256 binds
archives, staged files and manifests. The archive limit is 128 MiB with
10,000 members and 512 MiB expanded, including a separate 512 MiB limit on
materialized payloads. Use a trusted, private build directory.

Synthetic tests never dispense trust to a runtime, invoke inference, or
qualify a model or an install.

## Exercise packaging without a runtime

Use the native target triple printed by `rustc -vV`. With application and tooling
dependencies cached, this example runs on Windows PowerShell.

```powershell
cargo run --manifest-path tooling/Cargo.toml --locked --offline -- synthetic x86_64-pc-windows-msvc (git rev-parse HEAD)
```

The equivalent on Linux is

```sh
cargo run --manifest-path tooling/Cargo.toml --locked --offline -- synthetic x86_64-unknown-linux-gnu "$(git rev-parse HEAD)"
```

This builds the trusted app and three helpers, stages Cargo notices, verifies
the unpacked inventory and metadata, runs native first launch on the staged
and unpacked binary and checks the separate project after removal. All package
output is temporary. The synthetic marker replaces the entire runtime directory.
Archive fixtures separately exercise the staging rules.

## Manual candidates

The dispatch-only native-package workflow uses HTTPS curl for the pinned input,
then runs `package TARGET HEAD_SHA ARCHIVE NEW_OUTPUT_DIRECTORY` with Cargo
offline. Only use this mode on an authorized clean native build host. It
authenticates the input, binds the manifest into a separate release build,
checks doctor and manifest tampering, and executes the pinned server with
`--version`. It retains an unsigned, unqualified archive and artifact.json only
after verification. The OS loader, clean installation and unchanged ten-trial
genuine-read gate still require independent evidence. The offline classifier
tests do not perform any qualification trials.

## Deterministic proposal controls

Use a full-history clone with the preserved lab/scripted-runtime-session-v1
and lab/mock-transport-preflight-v1 refs available. The historical command
only reads Git objects and frozen evidence. The corrected commands run the
current Rust scripted harness. PHP is inert fixture text throughout.

```bash
tool=(cargo run --manifest-path tooling/Cargo.toml --locked --offline --)
lab=(cargo run --manifest-path rust/Cargo.toml --locked --offline --example matched_proposal_eval)
"${tool[@]}" historical
mkdir -p build
"${tool[@]}" manifest > build/input.json
"${lab[@]}" < build/input.json > build/session.json
"${lab[@]}" -- --transport-accounting < build/input.json > build/wire.json
"${tool[@]}" compare build/session.json build/wire.json
```

corpus.json contains the class bodies, prompts, changes and wrong replacements
from the coding_v1_corpus definitions at 8814ec53d6cc6bdb2bf6b6b0116c17e086c953da.
The tool verifies the original source blob identities and regenerates all 60
panels with the frozen input digest. It enforces byte equality for the 330-row
session and transport reports, checks the matched projection, and independently
reconciles budgets and ledgers. There are no semantic observations.

## Source and advisory checks

The parse-only TOML dependency reads manifests and lockfiles for the build
audit. The offline tests check both lock inventories, local source policy,
the Crossterm tree digest and simulated advisory responses. The explicit
`audit-osv NEW_REPORT` CI step additionally queries OSV via HTTPS curl with
public crate names and versions. Cargo offline mode alone does not disable
this separate network operation. Incomplete results and findings fail CI.

Both runtime inspection workflows are manual. `archive-url REVISION OS`
prints the pinned URL and `inspect REVISION OS ARCHIVE` verifies a local
file as input evidence. b6500 is historical only. Neither command extracts,
launches or qualifies a runtime.

## Trusted framework controls

The Rust integration tests embed the reviewed public inputs, expected
observations and wrong, narrow, partial and policy variants exported from
the checked-in corpus and bridge test at the pre-migration commit. The
validation and parameter fixtures preserve the original hidden and visible
assertions and use a fresh sibling marker. Normal tests verify the exact
fixture hashes and the 72 pure PHP, 15 framework and 9 route probe counts.

Only the separate hosted workflows run the two ignored tests. They require
the workflow-created disposable Laravel tree and PHP, Composer and Git.
They accept no candidate sources. The route job checks baseline, both
negative exits, the reference, registration, seed restoration and environment
integrity in detached worktrees. These controls do not establish evaluator
containment or authorize running generated applications.

## Static acceptance

Use `verify-package ARCHIVE ARTIFACT_JSON FULL_COMMIT ARCHIVE_SHA256 BUILD_JSON_SHA256`
only with independently reviewed commit, archive and build inventory identities.
This reads the archive without extracting or launching it. It rejects unexpected
members, wrong target headers, sensitive payloads, missing notices, an incorrect
runtime pin or differences between package bytes and the reviewed inventory.
It accepts only native single-architecture packages built by this driver.
To verify the extracted directory against the same independently reviewed
archive and inventory, leave that directory unchanged during the check and run:

```sh
cargo run --manifest-path tooling/Cargo.toml --locked --offline -- verify-installed INSTALL_DIR ARCHIVE ARTIFACT_JSON FULL_COMMIT ARCHIVE_SHA256 BUILD_JSON_SHA256
```

This also checks the installed build report and rejects missing, additional,
linked, or changed files, including unexpected directories. It reads neither
outside the supplied inputs nor runs any installed binaries. Synthetic tests
exercise this alongside archive verification in Linux, macOS and Windows CI.
Neither check establishes signing, loader behavior, lifecycle evidence, or
a packaged model result.

## Combined model-free controls

Use a clean full-history checkout with the evidence refs above and cached locked
dependencies. From the repository root, choose a fresh simple name.

```sh
cargo run --manifest-path tooling/Cargo.toml --locked --offline -- controls run local-one
cargo run --manifest-path tooling/Cargo.toml --locked --offline -- controls validate local-one
```

Keep the four logs under `build/local-one` with report.json. The focused suite
separates runtime_smoke from runtime_development because both register some
identical test names. The broad suite includes both. The runner checks the
pinned app tree, Cargo lock and vendor files, full Git ancestry, frozen evidence,
host, named controls, discovery counts and log hashes. Local files can be
edited and require independent review. A failed run must be retained separately
and cannot yield a validated success report.

This is a new native regression format. The scope differs from historical
schemas 5 and 6. Preserve those records and their original validators at the
corresponding commits. Native regression evidence never grants launch approval.
