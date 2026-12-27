# Reproduce a reviewed Laravel export

Use this when someone else reviews your resource or you need to rebuild it
later. For a single local review, read the generated files directly.
This procedure works with the existing rc.2 formats.

1. In a private development directory, run `./tinybuilder laravel-guide`
   without `--emit`. Save only the JSON from stdout as `spec.json` in
   UTF-8 without a BOM. Keep the migration timestamp and field order.
   Avoid Windows PowerShell 5.1 redirection. If you already exported,
   save just the reviewed `spec` object from `tinybuilder-plan.json`.
2. Use a [verified build](../GUIDED_PREVIEW.md) to export into a fresh
   directory outside the app. Inspect the plan, every listed file and
   the registration. Hash the **exported file**, since terminal preview
   output can include an extra newline.
3. Keep the spec, release, source commit, target, trusted archive digest
   and reviewed plan SHA-256 in a separate trusted review record. Resource
   names can disclose project details. Keep the record private.
4. A reviewer independently verifies the build and regenerates from the
   approved spec into another new directory. Compare the full plan digest
   against the trusted record. A mismatch stops reuse of that approval.
   Review changes before accepting a new digest, including after upgrades.

```sh
./tinybuilder laravel-plan --spec spec.json --emit review
sha256sum review/tinybuilder-plan.json
```

Use `shasum -a 256` on macOS or `Get-FileHash review/tinybuilder-plan.json -Algorithm SHA256`
on Windows. Run [preflight](2026-12-24-laravel-preflight.md) on the exact
fresh export and intended app. Exit 1 blocks integration and exit 3 still
requires review. Copy only reviewed, listed files. Keep the directories
stable. Never regenerate over installed code or reuse an applied migration
timestamp for a different migration.

## What this checks

The [planner](https://github.com/MrPunyapal/TinyBuilder/blob/5a1e48d0168454b59726f3e77c375a32da29d3ac/rust/src/laravel_builder.rs#L89-L106)
includes the normalized spec, registration and generated contents in the
plan. [Preflight](https://github.com/MrPunyapal/TinyBuilder/blob/5a1e48d0168454b59726f3e77c375a32da29d3ac/rust/src/laravel_builder/preflight.rs#L74-L87)
rebuilds from the bundle's own spec. A valid JSON-only export and a valid
Blade export can both pass those consistency checks for the same resource.
The independent digest distinguishes which plan was reviewed. A digest
beside an untrusted bundle cannot establish approval. It covers neither
the app, route placement, unlisted files nor subsequent edits.

The [guide test](../../rust/tests/laravel_guide.rs) replays four frozen
specs through `laravel-plan --emit` and compares every listed byte with
the guided export. The [preflight control](../../rust/tests/laravel_preflight.rs)
checks the two valid alternatives above. These controls do not measure
developer time saved or prove that a Laravel app works.
