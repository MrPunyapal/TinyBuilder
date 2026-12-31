# Windows rc.2 Unicode path check, 2026-12-29

All seven invocations returned the expected exit codes on one existing
Windows x64 PC. The [published guided preview](https://github.com/MrPunyapal/TinyBuilder/releases/tag/v0.1.0-rc.2)
ran from a separate working directory with spaces, accented Latin letters
and Devanagari in the paths. This records one model-free run with a
disposable directory skeleton. No PHP ran and no patch was applied.

## Inputs and invocation order

The Windows ZIP identified source `5a1e48d0168454b59726f3e77c375a32da29d3ac`
and target `x86_64-pc-windows-msvc`. The executable matched the ZIP entry.
The following names are relative to a common temporary root on a fixed
local drive. The private root is omitted. Each path argument was passed
as one absolute path, with no shell redirection.

- Executable `Tools स्थानीय/tinybuilder.exe`, working directory `Launch Here`.
- `SPEC` was `Review Zürich/résumé.json`, using the [SmokeNote JSON](https://github.com/MrPunyapal/TinyBuilder/blob/5a1e48d0168454b59726f3e77c375a32da29d3ac/rust/examples/native_package_smoke.rs#L195-L201)
  as UTF-8 without a BOM or trailing newline.
- `APP` was `Laravel Café` with `app/Models`, `app/Http/Controllers`,
  `database/migrations`, `resources/views` and `routes`. Its only files
  were `composer.json` containing `{"require":{"laravel/framework":"^13.0"}}`
  and `routes/web.php` containing `<?php` followed by one LF.
- `BUNDLE` was `नया Bundle` and `PATCH` was `review.patch`. Neither existed
  initially. The patch filename itself was ASCII.

| Arguments after the executable | Exit | Observed result |
| --- | ---: | --- |
| `--version` | 0 | `tinybuilder 0.1.0-rc.2` |
| `doctor --project APP` | 0 | Directory valid, runtime unchecked |
| `laravel-plan --spec SPEC` | 0 | JSON preview |
| `laravel-plan --spec SPEC --emit BUNDLE` | 0 | Five files and a plan |
| `laravel-preflight --bundle BUNDLE --project APP` | 3 | Manual review required, no patch |
| `laravel-preflight --bundle BUNDLE --project APP --patch PATCH` | 3 | Patch exported for review |
| Same patch command, same destination | 1 | Refused overwrite, original patch unchanged |

## Reviewer checks

Decode captured stdout and stderr as strict UTF-8. Compare the preview
and exported plan as JSON and the embedded specification with the input.
Check each listed file against its planned bytes, length and SHA-256.
The patch contained six file diffs and one registration for
`tinybuilder/smoke-notes.php`. Its digest matched the CLI output and
remained identical after refusal. All these checks passed.

| Artifact | SHA-256 |
| --- | --- |
| Windows ZIP | `23724fc142f5afb5d8638d236b459fb8dad5d690c639f6302e1bedb6cbb39c58` |
| Executable | `dbd94a32b5b2f7a273afe35dda330c36b8fcf9b5be52b2716f6d220bc0f893cd` |
| Specification | `9780f6f214a28eabd22c1f8c9fed01565b95eeb18b05e248d929dc2e6aef68ab` |
| `tinybuilder-plan.json` | `e02d0cb9c50840a3414e5a0bea516d337ac4caa6fe179d108f0631f73b0f4383` |
| Review patch | `63fa59369736225811b8d37f252cb839df11a9d96fee5f99710ce484bd4a7660` |

The application inventory matched its initial snapshot after every call.
Compare relative names, directory entries, file hashes and modification
times within the same run. Inventory digests depend on local timestamps.

The original private 12-record JSONL log had SHA-256
`3eaecc39b40aa62a8684d263c7c772c9f947542efbfe21704b3258346a59b89f`.
This identifies the retained log only. A new run will have different paths
and timestamps. Raw logs and host identifiers are omitted.

`doctor` was a supplemental diagnostic. This check did not exercise
interactive guide input, terminal rendering, arbitrary Unicode or long
paths, fresh installation, or application behavior.
