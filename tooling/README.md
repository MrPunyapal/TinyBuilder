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
