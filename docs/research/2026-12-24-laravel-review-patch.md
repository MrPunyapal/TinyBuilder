# Laravel review patch — 2026-12-24

Local candidate based on `6b05e4815b875ba8f5be2a46d2e6f1e551242fd1`.
The [preflight limits](2026-12-24-laravel-preflight.md) still apply. The
command needs stable, trusted local directories. It cannot protect against
concurrent changes, verify application semantics or authenticate an export.

Only explicit `--patch` writes a file. Use a new `.patch` file in the
common parent of the two sibling directories. Use 1–80 ASCII letters,
digits, hyphens or underscores before the extension, starting with a
letter or digit. Device names are reserved. The writer syncs a temporary
file there and publishes it without replacing an existing path.

The generator uses planner-derived paths and bytes. Route context is
limited to a single PHP opening line or the exact starter in the trusted
Laravel fixture. Both require LF and a final newline. The hunk retains
the entire route file as context, adds one registration and specifies
no mode change. Git application can still change filesystem timestamps,
ACLs or line endings. A successful Git check cannot resolve route,
database, authentication or ownership assumptions.

## Local verification

Windows, Rust 1.96.1 and Git 2.45.2.windows.1. No PHP, Composer, real
application, model or hosted workflow was used.

```sh
cargo test --locked --offline --manifest-path rust/Cargo.toml -j 2 --test laravel_preflight --test laravel_guide
cargo test --locked --offline --manifest-path rust/Cargo.toml -j 2 --lib laravel_builder::
```

Eight preflight, four guide and 14 planner tests passed. In two disposable
Git fixtures, export a Note through the guide with a required title, table
and slug `notes`, and migration `2026_12_24_120000`. Use the starter with
Blade and a bare opening line without Blade. The [documented Git checks](../../README.md#export-an-optional-git-patch-for-review)
and application succeeded. All nine new files matched the planned sizes
and SHA-256 values. Each route file retained its original bytes followed
by just the registration and LF. Appending a stale line before checking
or checking a second time after application was rejected in both cases.

A synthetic Git index retained route mode 100755 after cached application.
A Windows junction alias of the output parent was blocked. Unix symlink
tests and hosted checks remain pending.
