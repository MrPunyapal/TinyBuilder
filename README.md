# TinyBuilder

TinyBuilder is an experimental Laravel bundle planner and read-only coding assistant. Inspect, read and
search source locally without a model. Optional model-backed questions require
a separately trusted llama.cpp runtime and an existing GGUF file. The
standalone preview remains [unqualified](docs/RELEASE_0_1.md).

## Try it without a model

Use Rust 1.88 or newer and Cargo from the repository root.

```sh
cargo build --manifest-path rust/Cargo.toml --locked --release
rust/target/release/tinybuilder doctor --project .
rust/target/release/tinybuilder read README.md --project .
rust/target/release/tinybuilder tui --project .
```

On Windows use `rust/target/release/tinybuilder.exe`. The terminal interface
requires interactive input and output. Press F1 for help. Use the
[line commands](rust/README.md) for scripts.

The native CLI does not expose general file mutation, shell commands,
live MCP, delegation or persistent memory. Select a trusted project.
Reading source can expose private data. See the [security guide](docs/SECURITY.md).

## Preview a Laravel CRUD bundle (experimental source)

Generate a model, migration, owner-scoped controller, route fragment and
optional Blade management screen from a bounded JSON resource specification.
No AI model, Python, subscription or PHP runtime is needed to generate a bundle.

```sh
rust/target/release/tinybuilder laravel-plan --spec docs/research/evidence/tool-first-laravel-web/project-tasks.json
rust/target/release/tinybuilder laravel-plan --spec docs/research/evidence/tool-first-laravel-web/project-tasks.json --emit ./new-bundle
```

The first command previews the complete plan as JSON. The second exports to
an exclusively new directory with an existing parent. It never overwrites
an existing output directory or applies changes to an existing app.
Review the files and `tinybuilder-plan.json`, verify that names/routes are
unused, then copy the files and append the registration snippet once to
`routes/web.php` in a trusted Laravel 13 development app. The app must already
have the standard bigint users table and web authentication; review the
migration before running it. The optional Blade screen requires no asset build.
Supported fields are string, text, integer and boolean.

This is deterministic, structured CRUD generation, not natural-language
app building or general AI coding. The current source feature is experimental
and is not part of the earlier packaged candidate.

## Development

```sh
cargo test --manifest-path rust/Cargo.toml --all-targets --locked
cargo test --manifest-path tooling/Cargo.toml --locked
```

- [Native build, synthetic package and benchmark checks](tooling/README.md)
- [Terminal controls](docs/NATIVE_TUI.md)
- [Project status](docs/PROJECT_STATUS.md) and [documentation](docs/index.md)
- [Migration and remaining gates](docs/research/2026-12-20-native-tooling.md)
- [Benchmark history](benchmarks/README.md) and [archived Python source](archive/python/README.md)

Historical prototype commands and research scripts are outside the supported
build. Preserve the [Windows validation failures](benchmarks/results/2026-11-16-windows-preview-validation.md)
and [parameter follow-up](benchmarks/results/2026-11-16-parameter-followup.md).
[Soup training](training/) remains separate from the product.

## License

[MIT](LICENSE)
