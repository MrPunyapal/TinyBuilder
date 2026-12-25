# Laravel integration preflight — 2026-12-24

Local Windows candidate against `8d7527fb928eba068663f5b567a6a3834e8b8a4b`.
The check uses the current deterministic planner and leaves both historical
template versions and their evidence unchanged.

## Scope

Only planner-derived files are inspected in addition to the bundle manifest.
Exact comparisons detect drift, but cannot authenticate an export. Ignore
unlisted files. Destination checks inspect metadata only. Missing TinyBuilder
namespace directories are reported for manual creation. Existing destinations,
unexpected parent types, missing base directories, links and Windows reparse
points block integration. Use a fixed local drive on Windows.

The two app inputs must be single-link regular UTF-8 files of at most 32 KiB
each. Only simple Laravel framework requirements such as `^13.0`, `13.*`
or `13.49.0` are recognized. The route file must start with a PHP opening
tag after optional whitespace. Literal URL or name matches block even in
comments or longer prefixes. Other route files, grouped routes, aliases,
database state, middleware, permissions and installed versions require
human review. Filesystem checks cannot protect against concurrent replacement.

## Model-free checks

Run from the repository root with cached dependencies.

```sh
cargo test --locked --offline --manifest-path rust/Cargo.toml -j 2 --lib laravel_builder::
cargo test --locked --offline --manifest-path rust/Cargo.toml -j 2 --test laravel_preflight --test laravel_guide
cargo test --locked --offline --manifest-path rust/Cargo.toml -j 2 --test release_cli laravel_
cargo test --locked --offline --manifest-path rust/Cargo.toml -j 2 --lib project::tests
```

Rust 1.96.1 on Windows passed 14 builder, 5 preflight, 4 guide, 3 Laravel
release CLI and 8 project tests. The synthetic CLI tests compare directory
contents before and after inspection and cover collisions, route uncertainty,
hard links, missing inputs, oversized files and export drift.

A separate synthetic guide export returned exit 3 with a relative bundle
path. Replacing the project root or the model namespace directory with an
NTFS junction returned exit 1 in each case. Windows symlink creation required
unavailable privileges. The Unix symlink regression awaits a Unix runner.
No real app or PHP behavior was tested.
