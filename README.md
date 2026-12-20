# TinyBuilder

TinyBuilder is an experimental read-only coding assistant. Inspect, read and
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
