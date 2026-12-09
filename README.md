# TinyBuilder

TinyBuilder is an experimental command-line tool for inspecting source code
with optional local models. The read-only Rust CLI reads, searches, and
inspects projects without a model. For questions that use a model, it works
with llama.cpp and a GGUF file you supply. File editing, command execution,
and MCP are features of the separate Python prototype.

The standalone 0.1 preview is on hold pending runtime, model, and clean-machine
checks. The Python prototype is available from source for development and
benchmarks. See the [release requirements](docs/RELEASE_0_1.md).

- [Documentation](docs/index.md)
- [Build the Rust CLI](rust/README.md)
- [Run the Python prototype](docs/QUICKSTART.md)
- [Project status](docs/PROJECT_STATUS.md)
- [Benchmarks and results](benchmarks/README.md)

## Python prototype

Install Python 3.10 or later and start a local OpenAI-compatible server such as
Ollama or llama.cpp. Install your model separately. With
`qwen2.5-coder:3b` already available in Ollama, try a read-only inspection from
the repository root.

```bash
python -m pip install -e .
ollama list
tinybuilder doctor --project .
tinybuilder chat "Use read_file to inspect pyproject.toml and report the exact project name." \
  --project . --model qwen2.5-coder:3b \
  --tool-protocol strict-json --strict-json-profile constrained --verbose
```

Check for a successful `read_file` event and compare the answer with the
file. The `--verbose` log records tool names and outcomes. It omits file
contents, tool arguments, and model responses.

The default endpoint is Ollama at `http://127.0.0.1:11434/v1`. To use a
llama.cpp server, pass its URL with `--base-url` and select the model it serves.
The [Python quickstart](docs/QUICKSTART.md) covers PowerShell setup and
troubleshooting.

### Tool calls and permissions

Native tool calling is the default. The optional strict JSON protocol accepts a
single validated JSON object and supports five local tools. The optional
`constrained` profile asks the server to apply a JSON schema. It requires
server support for `response_format`.

The Python CLI requires `--allow-write` for local file edits and `--allow-exec`
for local commands. Use these flags only in a trusted disposable project.
Without `--exec-command`, `--allow-exec` permits arbitrary commands under your
account. An exact argument array controls which process starts. That process
can still change files or launch other commands. See the
[security guide](docs/SECURITY.md) for isolation requirements.

```bash
tinybuilder chat 'Run the tests' --project /path/to/disposable-app --allow-exec \
  --exec-command '["php","artisan","test"]' --verbose
```

### Laravel Boost

Install Boost in an existing Laravel app.

```bash
composer require laravel/boost --dev
php artisan boost:install
```

Use native tool calling with the [example configuration](examples/mcp.json).
TinyBuilder starts `php artisan boost:mcp` from the Laravel project directory
and discovers the server's available tools. MCP servers run separately and
can write files or run commands regardless of TinyBuilder's local permission
flags. Configure only servers you trust.

```bash
tinybuilder chat "Use Boost to inspect my Laravel version and suggest a test" \
  --project /path/to/laravel-app \
  --mcp-config /path/to/tinybuilder/examples/mcp.json
```

### Project preferences

Use `tinybuilder memory` to store explicit preferences per project. It saves
those preferences in `~/.tinybuilder/memory.sqlite`. Tool results and
conversation context are used for the current run.

```bash
tinybuilder memory set test_runner Pest --project /path/to/laravel-app
tinybuilder memory list --project /path/to/laravel-app
tinybuilder memory delete test_runner --project /path/to/laravel-app
```

## Tests and benchmarks

```bash
python -m unittest discover -s tests -v
cargo test --manifest-path rust/Cargo.toml --locked
```

The Python suite uses a fake model and MCP server. The
[benchmark guide](benchmarks/README.md) covers the separate Laravel and
local-model evaluations. The
[Windows validation report](benchmarks/results/2026-11-16-windows-preview-validation.md)
and [parameter follow-up](benchmarks/results/2026-11-16-parameter-followup.md)
record the results and failures of the historical Python preview.

[Soup training files](training/) are separate from the CLI. The starter
configuration and sample traces are for format checks. See the
[model research notes](docs/research/2026-11-26-specialized-model.md) for the
conditions for training.

## License

[MIT](LICENSE)
