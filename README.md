# TinyBuilder

TinyBuilder is an experimental Laravel bundle planner and read-only coding assistant. Inspect, read and
search source locally without a model. Optional model-backed questions require
a separately trusted llama.cpp runtime and an existing GGUF file. The
earlier general standalone candidate remains [unqualified](docs/RELEASE_0_1.md).

## Download the guided Laravel developer preview

[**v0.1.0-rc.2**](https://github.com/MrPunyapal/TinyBuilder/releases/tag/v0.1.0-rc.2)
is available for Windows x64, Apple Silicon macOS and Linux x64 (glibc 2.35
baseline). No Python, Rust, model or subscription is required for the downloaded
guided CLI. Follow the [preview quickstart](docs/GUIDED_PREVIEW.md) to verify
and unpack the archive. This unsigned, unnotarized prerelease supports only
`laravel-guide`, `laravel-plan` and `laravel-preflight`; it does not qualify
other experimental commands. Your target Laravel app still needs its normal
PHP/Laravel development environment.

Before integrating into an authenticated app, review the
[Laravel 13 starter checklist](docs/research/2026-12-25-laravel-starter-integration.md).

The [proposed developer trial](docs/research/2026-12-26-guided-developer-trial.md)
describes how to compare completed integrations with an Artisan workflow.

## Try experimental source commands without a model

For source builds (not required for the downloaded guided preview), use
Rust 1.88 or newer and Cargo from the repository root.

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

## Build one Laravel resource interactively

Use the downloaded executable as described in the quickstart, or run this
from PowerShell after the source build above. Choose a new
directory outside your app with an existing parent.

```powershell
.\rust\target\release\tinybuilder.exe laravel-guide --emit ..\new-bundle
```

Enter one answer per prompt. This example includes a Blade screen.

```text
crud
ProjectTask
tb_project_tasks
project-tasks
2026_12_23_180003
yes
title string required 48
details text nullable 200
effort integer nullable
completed boolean required
done
```

After integration, the JSON endpoints use `/tinybuilder/project-tasks`.
With Blade enabled, sign in and open `/tinybuilder/project-tasks/manage`.

Review every field, length, route and file path. Type `export` only if
the list covers your request. Use `edit` to return to fields and `undo`
to remove the last one. In an interactive terminal, rejected field edits
show an error without losing accepted fields; correct the input or type
`:cancel`. Invalid/reserved field names, relationship-style fields, other
invalid non-field prompts, overlong or non-ASCII lines, cancellation and
EOF still stop without exporting.
Redirected input stops on any invalid answer. No migration or PHP runs.

Only one owner-scoped Laravel 13 CRUD resource is supported. Owner and
timestamps are automatic. Enter 1–16 fields. Omitted string and text
limits default to 255 and 4096 respectively. Use `no` to skip Blade.
Choose `relationships`, `credentials` or `other` to stop for unsupported
scope. Never enter secrets. Name checks (including reserved names and
`_id` or `_ids` suffixes) cannot determine intent or detect missing fields.

Table names are limited to 47 ASCII characters so the generated index
name fits MySQL's 64-character limit without a database prefix. Review
index and foreign key names manually for custom prefixes or stricter engines.
Avoid `sqlite` and names beginning with `sqlite_`. SQLite reserves that
prefix for internal objects, including the index generated for a table
called `sqlite`. Source builds reject these names. Check manually with rc.2.

Omit `--emit` for preview only. Prompts go to stderr and the reusable
specification goes to stdout as UTF-8 JSON without a BOM. Windows
PowerShell 5.1 redirects with `>` as UTF-16. Use the interactive
`--emit` workflow above to avoid shell encoding conversions. If saving the
preview for `laravel-plan`, choose UTF-8 without a BOM in your editor.
If the file starts with a byte order mark, reopen it in its original
encoding and save a UTF-8 copy without a BOM. Removing only the first
two bytes of a UTF-16 file leaves the JSON incorrectly encoded.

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
Supported fields are string, text, integer and boolean.

To reproduce a review, [save the spec and compare the exported plan digest](docs/research/2026-12-26-reviewed-export.md).
Preflight alone cannot tell which valid export someone approved.

### Check an export against an existing Laravel 13 app

Use a trusted local export from `laravel-guide` or `laravel-plan` and the
same builder version. Run this before copying anything.

```powershell
.\rust\target\release\tinybuilder.exe laravel-preflight --bundle ..\new-bundle --project ..\my-app
```

The command regenerates the plan, compares the listed files byte for byte
and reports destinations relative to the app. It never applies changes
or starts PHP, Composer, migrations or a model.

- **Exit 1 — BLOCKED.** Resolve collisions, unsafe paths, missing app
  directories, unsupported metadata or possible existing registrations.
- **Exit 3 — REVIEW REQUIRED.** No blocker detected. Review the listed
  paths, class names, route groups, table and migration order manually.
  Confirm Laravel 13, standard bigint users, web authentication and CSRF.

Neither result authorizes installation. The check reads only bounded
`composer.json` and `routes/web.php` content in the app. Literal route
matches can include comments and miss dynamic registrations. Use stable
directories without concurrent writers. See the [limits and checks](docs/research/2026-12-24-laravel-preflight.md).

Generated classes use `App\` under `app/`. Check Composer resolves both
the model and controller, especially on custom layouts. The source build
flags an unrecognized `autoload.psr-4` mapping for review. Alternative
loaders can work, and a conventional mapping cannot prove resolution.
The published rc.2 requires this check manually.

For manual integration, review the bundle, copy only the listed files into
unused destinations and insert the registration snippet once in active PHP
in `routes/web.php`, before any closing `?>` tag and outside unintended route
groups. The plan's “append” instruction refers to the end of the active
PHP code. Review the migration before running it. The optional Blade screen
needs no asset build.

### Export an optional Git patch for review

To keep the integration in one diff, put the exported bundle and the app
in separate sibling directories. Choose a new patch name beside both.

```powershell
.\rust\target\release\tinybuilder.exe laravel-preflight --bundle ..\new-bundle --project ..\my-app --patch ..\notes.patch
```

The default preflight stays read-only. With `--patch`, exit 3 includes a
patch filename and SHA-256 for review. TinyBuilder never applies the patch.
The diff adds the planned files and appends one registration, so do not
also copy the bundle or append the line yourself.

Patch export accepts only the exact starter welcome route or a file
containing just `<?php` and one LF. For custom PHP, CRLF or other input,
use the manual workflow above. Do not replace your routes to pass this check.

Read the full diff and verify the digest. In a clean, trusted development
checkout, check the patch first. Run the second command only after the
check and the manual review above both pass.

```powershell
git -C ..\my-app -c core.autocrlf=false -c core.eol=lf apply --check --whitespace=error-all ../notes.patch
git -C ..\my-app -c core.autocrlf=false -c core.eol=lf apply --whitespace=error-all ../notes.patch
```

Review Git attributes and filters before applying. They can change bytes.
Compare the resulting files with the plan. Regenerate and review if inputs
change. See [patch scope and synthetic checks](docs/research/2026-12-24-laravel-review-patch.md).

[Blade v2 form recovery](docs/research/tool-first-blade-v2.md) passed
[hosted Laravel 13 fixture checks](docs/research/2026-12-24-tool-first-blade-v2-results.md)
for failed creates and edits. The earlier model pilot used v1 templates.

This is deterministic, structured CRUD generation, not natural-language
app building or general AI coding. The guided rc.2 archive includes the three supported
structured commands; natural-language modes remain experimental and
unqualified.

### Prepare a plain-English intent request (experimental)

```sh
rust/target/release/tinybuilder laravel-intent --prompt "Build a private note resource with a required title and a Blade management screen" --migration 2026_12_23_180006 > request.json
rust/target/release/tinybuilder laravel-intent --prompt "Build a private note resource with a required title and a Blade management screen" --migration 2026_12_23_180006 --response completion.json > reviewed-spec.json
rust/target/release/tinybuilder laravel-plan --spec reviewed-spec.json
```

The first command prepares a bounded chat-completion request with an
experimental llama.cpp grammar. It does not launch a model or send a request.
The second imports an externally obtained full completion response (one
stopped assistant text choice). It rejects incomplete or malformed responses,
explicit unsupported markers, model-proposed relationship-style field names
ending in `_id` or `_ids`, and specs that fail the builder's validation.
The suffix check is deliberately conservative; it cannot detect every omitted
relationship or otherwise prove intent. An explicitly authored scalar ID is
still possible through `laravel-plan`; relationships are not generated.
Success returns only a canonical resource spec.
Migration identity is explicitly provided by the developer. Review the
spec against the original task before using the existing `laravel-plan`
command; shape validation does not prove the response matches the prompt.

The redirection examples assume a POSIX shell or PowerShell 7.4 or newer.
Windows PowerShell 5.1 writes UTF-16LE with a byte-order mark using `>`;
`laravel-plan` and `laravel-intent --response` require UTF-8 JSON without a
byte-order mark. Save the JSON in an editor using UTF-8 (not UTF-8 with BOM),
or use the checked-in specification above for model-free generation. If
using the local interactive command below, `--emit` avoids the JSON file
round-trip entirely.

The [one-task local pilot](docs/research/2026-12-23-tool-first-intent-pilot-results.md)
verified constrained model-to-spec output against an independent oracle on one
Windows host. It does not establish general model quality or end-to-end app
building. The prompt and response files may contain user data; retain
them only when appropriate.

### One-command local Laravel build (experimental Windows profile)

With the exact existing, reviewed Windows x86-64 CPU-only llama.cpp b12658
binary in a directory by itself and Qwen2.5-Coder-1.5B-Instruct Q4_K_M GGUF:

```sh
tinybuilder laravel-build --prompt "Make a private Note resource with required title and optional memo, and a Blade screen" --migration 2026_12_23_193001 --runtime ABSOLUTE_RUNTIME_DIRECTORY --model ABSOLUTE_GGUF_PATH --confirm-local --emit ./new-bundle
```

`--confirm-local` explicitly allows one local inference; no remote API,
subscription, Python, model discovery or download is involved. The runtime
and GGUF must match the reviewed SHA-256 pins, the account must be non-elevated,
and at least 6 GiB RAM must be available. The process is supervised, bounded,
and stopped before showing the validated resource spec. Accept the spec only
if it matches your request, then type exactly `yes` and press Enter to export
to a new folder. Omit `--emit` for canonical spec JSON only (stdout).
Local metrics go to stderr.
Use `laravel-plan` later to preview or export an edited, reviewed spec.

In a local trial folder containing `tinybuilder.exe`, `runtime/llama-server.exe` and `models/1.5b.gguf`, the explicit runtime and model options are optional; the exact sibling paths are verified, not searched. The migration timestamp defaults to the current UTC time when omitted. Do not use that default if you need a specific migration identity.

The supported profile is source-only on existing Windows; a signed portable
installer and other CPU/OS runtime profiles remain unqualified. This is not
an OS sandbox or full-code agent. The runtime can consume local resources and
operate with your user's permissions. A model can misunderstand a prompt.
An explicit unsupported response or invalid proposal stops export. A valid
proposal can still omit unsupported parts of your request. The
[eight-request trial](docs/research/2026-12-23-tool-first-laravel-reliability.md)
passed 6/8 overall and produced the required explicit refusal in 0/2
unsupported cases. Check every requested feature before approving export.
Application integration and migrations remain manual review steps.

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
