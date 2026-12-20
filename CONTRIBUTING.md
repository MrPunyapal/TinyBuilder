# Contributing

Keep changes focused and reproducible. Read [AGENTS.md](AGENTS.md) and use
the [native checks](tooling/README.md). Include the exact commit, test
commands, results, skips and limitations. For offline checks, cache the locked
Cargo dependencies before adding `--offline` to the test commands.

```sh
cargo test --manifest-path rust/Cargo.toml --all-targets --locked
cargo test --manifest-path tooling/Cargo.toml --locked
```

Use model-free fixtures by default. Keep trusted framework controls separate
from generated proposals. Do not commit weights, API keys, private data,
downloaded documentation caches or unlicensed training traces. Report real
inference and clean-host observations separately from deterministic tests.

See the [native quickstart](rust/README.md), [security guidance](docs/SECURITY.md)
and [release contract](docs/RELEASE_0_1.md).
