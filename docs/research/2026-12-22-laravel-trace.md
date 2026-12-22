# Laravel web post creation · one proposed Windows attempt

Base `2954ae40a25b33729fe9f97d7d346851115cacdd`. Model-free preparation
only. The [Rust example](../../rust/examples/laravel_trace.rs) is source-guided
and extractive. It tests whether the model can select the right lines among
real PHP excerpts. Paths and windows are supplied. It does not measure
autonomous repository navigation, free-form reasoning or general accuracy.

## Reproduce without inference

Export committed app, routes and tests from the trusted local basic-crud
repository at `a1ee55cfbcad94c2ac83071fdd5b9649e36aad4b` with git archive
into a disposable directory. Do not include working tree edits, vendor,
environment files or Git metadata. No PHP execution. From TinyBuilder root,
with TB_TRACE_EXPORT set to the absolute export directory, run

```powershell
cargo run --locked --offline --manifest-path rust/Cargo.toml --example laravel_trace -- $env:TB_TRACE_EXPORT
cargo test --locked --offline --manifest-path rust/Cargo.toml --example laravel_trace -- --include-ignored
```

Ordinary builds allow preview only. The project reader requires five complete
files. In WINDOWS order, LF-normalized contents joined by one NUL hash to
`23f073beca8795e462e4b4b0a4dce07c863d3a2847e4f91e8cd61801d0cec0b7`.
Only numbered excerpts enter the prompt.

> For POST /posts, which route registers it, which line passes validated data to the action, what is the title limit, where is the post inserted and which test asserts persistence?

The last instruction is “Answer with five source line numbers in question order, separated by commas without spaces. Give only the numbers and commas.”
The independently read oracle is `27,55,32,18,133`. Keep it outside input.

| Evidence | Expected fact |
| --- | --- |
| routes/web.php 27 | Active posts resource route, excluding commented examples |
| app/Http/Controllers/PostController.php 53–55 | store passes validated StorePostRequest data to CreatePostAction |
| app/Http/Requests/StorePostRequest.php 32 | title required, max 100. The nearby slug limit differs |
| app/Actions/Posts/CreatePostAction.php 16–18 | Post::query()->create($data) |
| tests/Feature/Http/Controllers/PostControllerTest.php 117–135 | can create post submits posts.store and asserts the title in posts |

The invalid-data case checks missing fields. No claim that a 101-character
title has a boundary test. No tests from the Laravel fixture were executed.
A correct selection displays source lines from the verified in-memory snapshot.
Any other text, extra choice, tool call, truncation, changed source, missing
telemetry or failed cleanup blocks acceptance. Mock success is plumbing evidence.

## Private admission proposal · no launch authorization

- Exact local CPU server, 11,692,544 bytes, SHA-256
  `3bfdc76d25ce2a4a26327a14879616a8b07355fb45fcb9a892303535550a0a10`.
  Source `03813c56e47f6cd7a9b9bc2ad8edcebed88ce342`, MSVC 19.52.37029.0,
  local fingerprint `b1-03813c5` from generated build-info. Static backend
  discovery patch SHA-256 `bea6d65fdd9ecc826b8e87e9772ac2857b9a207d1f0daa742e4dcdee578849b5`.
  Reverse patch check passed against the two modified backend files.
  Build cache shows CPU on, shared libraries, RPC, backend DL, OpenMP and
  GPU backends checked off. DUMPBIN showed Windows/CRT imports only.
  Recheck build provenance independently. No fallback to the RPC-bearing
  archive or packaged runtime. Product admission unchanged.
- Existing Qwen2.5-Coder-1.5B-Instruct Q4_K_M from revision
  `f86cb2c1fa58255f8052cc32aeede1b7482d4361`, 1,117,320,768 bytes,
  SHA-256 `cc324af070c2ecbfd324a30884d2f951a7ff756aba85cb811a6ec436933bb046`.
  Reused [template identities](../../rust/examples/smoke/qwen/README.md).
  ASCII Qwen2 byte-pair encoding from local GGUF metadata reproduced the
  prior 34 IDs first. New rendered SHA-256
  `0b2f5e3bbd2816525d651f860c63107b80e3d180fc2f0fbd7bf43306fd2a8146`,
  2,453 bytes, 712 IDs pinned in source. Require exact authenticated
  template, tokenizer IDs and chat input count before completion.
- Use the verified private single-file directory, never the shared temporary
  build location. System32 comparisons matched retained hashes. Recheck
  ACLs, links, DLL resolution, security advisories including RPC exclusion,
  licenses, non-elevation, no competing server and current headroom before
  binding. Connected development machine only. No isolation claim.
- After independent review, bind the reviewed 40-hex source and SHA-256 of
  a new private [record](../../rust/examples/laravel/live.rs) at build time
  via TB_LARAVEL_SOURCE and TB_LARAVEL_RECORD_SHA256. Use only verified
  absolute runtime directory and model file, a fresh 32-hex attempt and
  explicit attestations. Independently verify resulting driver digest.
  Require separate expiring owner consent naming those digests, operator,
  connected host and one attempt. No prior approval carries over.
- Only then consume the external reservation durably before driver entry.
  Proposed argv is the absolute driver, absolute export, --laravel-v1,
  absolute record, driver SHA-256 and attempt ID. No shell. The driver
  locks artifacts, exclusively creates and flushes the model-side marker,
  and uses the [existing supervisor](../../rust/examples/smoke/driver.rs).
  Any error, interruption or missing report consumes the attempt. No retry.
- One authenticated loopback session, fresh bearer and alias, owned listener,
  missing and wrong credential rejection, CPU only, no agent, UI, external
  tools, edits or actions. One nonstreaming completion, seed 1, temperature
  zero, context 4096, one slot, at most 16 output tokens (15 expected plus
  possible stop), 2 MiB HTTP body cap. Only public readiness can poll.
  Deadlines in seconds are startup 180, template/token 5, completion 120,
  cleanup 5 and total 310. Sample driver plus owned Job below 4 GiB working
  set and at least 2 GiB available. Abort on missing measurements or Ctrl+C.
  Independently observe processes, modules and listeners. Stop only the owned
  Job, join, require exit, empty Job and released listener. Preserve private
  report, timing, memory, forced shutdown and failures without credentials.
