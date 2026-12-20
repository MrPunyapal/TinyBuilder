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
