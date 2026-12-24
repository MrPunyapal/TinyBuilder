# Blade v2 form recovery candidate

**Update, 2026-12-24.** The [hosted Laravel fixture passed](2026-12-24-tool-first-blade-v2-results.md).
The original prequalification protocol follows. The
[expected bundles](evidence/tool-first-laravel-blade-v2/expected-bundles.json)
are candidate byte pins generated from human specifications on top of
`0427ee45361e37739f4577d33fb455caf1c01d4c`. They describe expected
output and provide no independent evidence of application behavior.

After the controller resolves the owner or owned record, it stamps HTML
input with the resource, owner and create or edit target before validation.
The view uses that marker only to select flashed values after an error.
It never grants access. Missing keys retain saved values, explicit nulls
can clear nullable fields, and arrays fall back to the saved value.
Existing owner queries, CSRF fields, escaped output and JSON routes remain.

## Compatibility

Inventory and ReadingEntry retain their original plans. Only the controller
and view change in each of ProjectTask and ChoreItem. Check the original
[web pins](evidence/tool-first-laravel-web/expected-bundle.json) and
[pilot observation](evidence/tool-first-laravel-intent/result.json)
separately. The historical inference produced v1 output. Its observations
and the [reliability failures](2026-12-23-tool-first-laravel-reliability.md)
stay with that version. ChoreItem v2 consumes only the human-authored
`pilot.json` expected spec. Never replace a v1 hash with a v2 result.
For v1 reproduction use the unchanged base revision in isolation.

## Single disposable qualification

After independent review, use the existing
[trusted-tool-first job](../../.github/workflows/tool-first-laravel.yml)
on the reviewed revision, once, with a fresh disposable starter.

1. Verify the pinned Laravel starter commit and tree. Run the locked Rust
   planner tests and generate the four trusted bundles. Check each plan,
   path, file size and SHA-256 before running PHP. Discard the entire
   fixture on any mismatch. Never wire a model proposal or existing app.
2. Use the job's audited Composer lock, PHP 8.5.14, test-only login route,
   array session and in-memory SQLite. Run the backend suite (6), existing
   Blade diagnostics, Blade acceptance (3), [form recovery](evidence/tool-first-laravel-blade-v2/ToolFirstBladeEditTest.php)
   (2) and ChoreItem acceptance (4). Require 15 acceptance tests with
   zero failures, errors or skips and a successful diagnostic run.
3. Record the exact source, job link, manifest digest and counts in a new
   results document. Discard the starter. A pass covers the trusted fixture
   only. Browser CSRF enforcement and model reliability remain separate.
