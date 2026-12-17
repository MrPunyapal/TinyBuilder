# Native terminal foundation · 2026-12-16

From the repository root with a locked native build, run
`rust/target/release/tinybuilder tui --project .` (use `tinybuilder.exe` on Windows).
The directory defaults to `.`. Try `/inspect Cargo.toml` inside the Rust project,
`/search TinyBuilder` or `/cat README.md`. No Python, server, model or network is
needed. Both streams must be interactive. For scripts keep using `inspect`,
`search` and `read`. The default line app and its optional AI flow are unchanged.

| In this session | Effect |
| --- | --- |
| F1 or `/help`, `/status`, `/project` | Commands, capabilities, canonical project root |
| Enter, F2, Left/Right, Home/End | Submit, insert newline, move by grapheme, jump to start/end of draft |
| Backspace/Delete, Esc | Delete adjacent grapheme, discard idle draft and return to bottom |
| Up/Down, PgUp/PgDn | Scroll activity by line or page |
| `/clear`, `/quit` | Forget activity, close session |
| Esc or Ctrl+C during inspection | Request cancellation and discard the result. Ctrl+C exits when idle. |

Only `/inspect` accepts a multiline argument. Paste arrives as a single draft
where the terminal reports bracketed paste. Ctrl+J and Shift/Alt+Enter also insert LF
when distinguishable. `/model /agents /context /diff /approve /stats /history
/mcp /settings` are unavailable. Plain text never becomes a tool request.

## What runs

- [Session](../rust/src/application.rs) owns one canonical project, a closed
  command registry, typed inspection jobs, opaque completions and typed activity.
  [The CLI](../rust/src/main.rs) and jobs call the same
  [Project](../rust/src/project.rs) reads and literal search and
  [context::retrieve](../rust/src/context.rs). Preserve CLI output and lab separation.
  Existing path, link, size and scan checks apply. This assumes a trusted local
  root without a hostile concurrent writer. It is not an OS sandbox.
- [Terminal adapter](../rust/src/tui/mod.rs) owns only editing, layout, keys and
  scheduling. One explicit request can spawn one scoped thread. Its join handle
  holds at most one completion. No backlog. Identity must match the current
  job. A cancellation prevents pending work or suppresses a late result.
  Existing synchronous scans (including Rayon) can still take time. Shutdown
  restores the screen before waiting for an outstanding scan. Blocked filesystem
  I/O can delay exit. Input blocks when idle, with a 40 ms poll only while busy.
- Input is capped at 8 KiB. Scrollback evicts oldest events at 80 records or
  128 KiB of text. Each display excerpt stops at 512 lines or 64 KiB plus
  a truncation marker. The view caches wrapped lines until content or width
  changes. Terminal libraries and OS input buffers can allocate before these
  application limits, particularly for a paste. No history file or SQLite.
- [View](../rust/src/tui/view.rs) keeps project, session, source, errors,
  cancellation and unavailable actions legible without color. Below 64 columns
  shortcuts collapse. Below 24×6 a resize hint replaces content. Explicit labels
  and a continuation gutter separate source from tool outcomes. Future model
  replies and approval requests need distinct untrusted-answer and pending-review
  labels. No fabricated responses or telemetry. Use linear CLI output for
  screen readers. Full-screen accessibility and font-dependent widths need
  user testing.
- [Screen guard](../rust/src/tui/screen.rs) rejects raw mode
  when Crossterm reports it. On Unix this reflects the library's in-process
  saved state only. On Windows it checks console input flags. Neither proves
  that another application left the terminal in its default state.
  After enabling raw mode it arms rollback before alternate-screen or paste
  setup. On exit, I/O error or unwind it attempts all repairs independently,
  shows the cursor and restores Windows console modes. The standalone command
  temporarily suppresses panic payloads and restores the previous hook after
  catching unwind. Assume a visible cursor and ordinary main screen on entry.
  Abrupt process kill, abort and a disconnected terminal cannot guarantee
  recovery. Untrusted controls, including ANSI/OSC introducers and bidi
  overrides, are escaped. CRLF is a line break. No raw model or tool text
  reaches the terminal writer.

## Dependency decision

Use [Ratatui 0.30.2](https://ratatui.rs/installation/) (MIT, Rust 1.88)
with defaults off and `crossterm_0_29`. Its buffers, resize handling and
[TestBackend](https://docs.rs/ratatui/latest/ratatui/backend/struct.TestBackend.html)
avoid a custom terminal diff engine. [Crossterm 0.29.0](https://docs.rs/crossterm/0.29.0/crossterm/)
(MIT, Rust 1.63) covers Windows and Unix including Linux and macOS. Request
`events`, `windows` and `bracketed-paste`. The adapter also enables Crossterm
defaults including derive-more. Explicit lifecycle management extends
[standard cleanup](https://ratatui.rs/recipes/apps/panic-hooks/) to partial
setup, paste and original console modes. Target modern VT-capable consoles,
not legacy Windows paste. [unicode-segmentation 1.13.3](https://docs.rs/crate/unicode-segmentation/1.13.3)
and [unicode-width 0.2.3](https://docs.rs/crate/unicode-width/0.2.3) are
MIT OR Apache-2.0 (Rust 1.85 and 1.66). All four pins and lock acquisition
were separately approved. See [manifest](../rust/Cargo.toml) and [lock](../rust/Cargo.lock).

Cargo resolved for 1.88 with fallback. Direct dependencies rose from 11 to 15,
registry packages initially from 130 to 196 across targets, with no previous versions
replaced. The adapter builds into the ordinary binary, trading build size
for a single install and command. Offline builds require a populated cache
for the selected target. Use `--frozen` to refuse fetches and lock changes.
The repository OSV query on December 16 local time returned no known matches
for all 196 pairs. This is a snapshot. Recheck on CI and review all licenses,
including MIT notice retention and applicable Apache/Zlib terms, before any
distribution.

## Proposed boundaries, all disabled

1. **Runtime** — Adapt the existing supervised [runtime](../rust/src/runtime.rs)
   and [loopback](../rust/src/loopback.rs) after separate qualification.
   Follow the [reviewed experimental contract](https://github.com/MrPunyapal/TinyBuilder/blob/cc0493af8d9899eaf9585473423197adfc9f62ca/docs/research/2026-12-15-review-corrections.md).
   Report starting, authenticated readiness with runtime and model hashes,
   request ID and context limit, then one validated non-streaming completion
   or explicit rejection, cancellation, model error or infrastructure fault.
   Attach provider-reported prompt/completion/total usage, measured timing and
   process-tree peak with units, scope and source when available. Unknown
   stays unknown. Track child exit, owned stop and cleanup independently.
   Uncertain cleanup blocks reuse. Never promote a fixture to a measurement.
2. **Actions** — A proposal binds project, session, request, action kind,
   immutable payload digest, expiry and relevant preimage hashes. Show the
   exact diff, fixed test argv/cwd/environment policy, MCP peer/tool/arguments
   or worker scope and budget. Default deny. A UI vote cannot grant a capability.
   An approved backend would independently verify permission, isolation,
   freshness and a single-use decision for that exact scope. Reject replay
   and changed scope. Keep proposed, rejected, applied and independently
   verified distinct. Tool failure, cancellation and uncertain effects never
   imply success. No such executor or approval token exists today.
3. **Workers and MCP** — Start from the [direct inspection baseline](research/2026-12-09-phase53-pilot.md)
   (20/24 vs 19/24 for delegation and routing). Future Codex or Claude Code
   adapters should submit typed reads, never parse rendered text. Share one
   resident runtime only after qualification, with per-session context and
   output budgets, bounded admission, parent cancellation and no recursive
   delegation. Measure matched correctness and cost before expanding concurrency.
   Keep external results transient. See [migration gates](PYTHON_ROADMAP.md).

## Independent review corrections · December 16

The reviewed head `8e3981813ffc478e369a23b43ec3e614510bc368` remains an
ancestor. Corrected code and tests are at `a23fe782483afe153e6c8fb227557d63c3fa4f32`
(tree `94ec9cceee8ab5a016ad5f43ce6e47b446cd963d`). See
[PR #50](https://github.com/MrPunyapal/TinyBuilder/pull/50) for the
documentation-inclusive head, tree and hosted results.

**F1.** The [Ratatui backend](https://github.com/ratatui/ratatui/blob/e665c36cb14752a61cd777fbd06dbef8474f2add/ratatui-crossterm/src/lib.rs#L337-L340)
and Crossterm's [SIGWINCH handler](https://github.com/crossterm-rs/crossterm/blob/36d95b26a26e64b0f8c12edfe11f410a6d56a812/src/event/source/unix/mio.rs#L123-L135)
can independently reach the [Unix fallback](https://github.com/crossterm-rs/crossterm/blob/36d95b26a26e64b0f8c12edfe11f410a6d56a812/src/terminal/sys/unix.rs#L99-L105).
The approved [local patch](../rust/vendor/crossterm/src/terminal/sys/unix.rs)
returns the kernel window query result directly, including errors. It removes
the process import and both `tput` helpers. This covers both Unix event
sources and backend queries during viewport clearing. Windows retains its
console API. No helper was executed to demonstrate the fallback.

Reproduce from the cached `crossterm-0.29.0.crate`, SHA-256
`d8b9f2e4c67f833b660cdb0a3523065869fb35570177239812ed4c905aeff87b`,
upstream `36d95b26a26e64b0f8c12edfe11f410a6d56a812`. Extract only `src/`,
`Cargo.toml`, `.cargo_vcs_info.json` and [MIT license](../rust/vendor/crossterm/LICENSE)
under `rust/vendor/crossterm`, normalize CRLF to LF and apply the one-file
change above (`size` body `window_size().map(|s| (s.columns, s.rows))`,
also remove its unused lint allowance). Verify the pinned aggregate in
[audit_cargo.py](../acceptance/audit_cargo.py) and the single provider with
`cargo tree --manifest-path rust/Cargo.toml --frozen -i crossterm`. Vendor
Git tree `17204b56127021b7a0e3becff1eace257fa6ac7f`. Only that package's
registry source and checksum left the lock. Corrected lock SHA-256
`3bb801a87d591d02a3583e90ad7ae670272160c0fea7e2e7ed1f1dd128fee1c4`.
Repeat source review and digest verification on upgrades. Retire the patch
only after verifying upstream has no equivalent fallback.

**F2.** A fixed viewport disables implicit allocation during construction
and redraw. [Display](../rust/src/tui/screen.rs) checks the visible size
before construction and on each dirty draw. Resize events signal a fresh
query, since Windows buffer dimensions may differ from the visible window.
Both axes must be positive. Limits are **500 columns, 240 rows and 60,000
cells**, using checked multiplication. This fits 500×120 or 250×240. Small
nonzero windows retain the resize hint. A 48-byte Cell on Windows x64 costs
5,760,000 bytes across both full buffers at the cap. Leave headroom for
vector capacity growth, transient diffs, graphemes and the bounded history.
This limits grid storage, not total resident memory. Invalid sizes and
query errors exit through the guard without rendering the rejected area.

**F3–F4.** Ctrl+C and Ctrl+J now accept either ASCII case. Uppercase text
without Control, Enter and F2 retain their meanings. The supported CLI uses
Clap's fallible parser, preserving help, version and exit codes. It escapes
controls and bidi markers in diagnostics. Normal diagnostic newlines survive.
If argv contains LF the rendered message is escaped as one block to prevent
forged rows.

**Verification.** On Windows x64 (rustc and Cargo 1.96.1, Python 3.12.14),
the frozen all-target suite below passed 141 tests and skipped the manual
timer. Cases include failed startup and resize, a changed backend size,
unwinding, cleanup failure, both key cases and malformed arguments
([diagnostics](../rust/tests/diagnostics.rs)). The frozen release build
was 5,005,824 bytes. A separate manual 1,000-edit TestBackend sample took
123.15 ms, excluding real terminal I/O and size queries. An isolated Windows
pseudo-terminal read `PRODUCT_VERSION`, exited on idle Ctrl+C with code 0
and restored cursor visibility and Ctrl+C handling. Python ran 312 tests
(310 passed, same two skips as below) and all 39 acceptance tests passed.
Compileall and doctor passed. OSV returned no known matches across 195
registry pairs plus patched Crossterm. Rust 1.88 and the other two targets
are checked by hosted CI, separate from these observations.

**Release gates.** The cached registry index marks inherited `serde`,
`serde_core` and `serde_derive` 1.0.229 as yanked. Resolve and independently
review them before release. No Serde change here. An upstream OSV match check
cannot establish the security of a local patch. Windows paste, real terminal
failure recovery and full-screen accessibility still require qualification.

## Combined model-free qualification

Runtime [PR #49](https://github.com/MrPunyapal/TinyBuilder/pull/49) landed as
`59a9cd9623fdea507769987ac5a656dc7c39b816`. Merge
`f397bc1ac282e587999aade37698da8bbd493439` preserves both reviewed heads,
`cc0493af8d9899eaf9585473423197adfc9f62ca` (runtime) and
`1be3d217454f68dd8ee063a8faa5fcbeac50bdba` (TUI). Against `d509cc2`
the 22 runtime and 70 TUI paths are disjoint. Comparing all 599 entries by
path, mode, type and object ID produced the exact union tree
`c8b4ebe15aadeb02c206cd3347db6900e5ae70c0`. This includes the 50 vendor
files and the unchanged TUI dependency identities above.

[The runner](../benchmarks/runtime_contract.py) requires all three pinned
ancestors and compares the complete candidate to that tree. Only regular-file
edits to the runner, [its tests](../tests/test_runtime_contract.py),
this document, [status](PROJECT_STATUS.md) and [Python inventory](PYTHON_ROADMAP.md)
are open for reconciliation. No directory grants. Independently review those
five diffs and the reference tree before relying on the runner. A program
cannot authenticate its own source or editable local evidence.

Schema 5 remains specific to the original stack. Its seven logs and report
(SHA-256 `3d2d658037e25dee75fce62168009c73dc03699d7516794a481e9f5a8401d25d`)
stay with the reviewed runtime checkout. Schema 6 adds the actual source tree,
review scope, canonical and checkout lock hashes and vendor identity. The
scope digest is `8330dbc386afe6c13d17d792ce558ef057606c381ec35758b28e90030744d6d8`.
The original ownership reconstruction, corrected Windows blob, historical
evidence and named controls remain required. Full runs also require the TUI,
CLI, vendor audit and notice regressions.

At `c08a391f1693115fa943dd852f5f651faf8e9617` (tree
`d9e9b0a73ddb5c999c279e19f5d9c5d62873b25d`), 29 native and nine Python
focused checks passed on Windows x64. The validated focused report in
`build/tui-runtime-50-focused/` hashes to
`c44867f87687215f380b3a1676edadd6f6dcb05e94ab5e241e059cb485f30fb7`.
The full schema 6 report and seven logs remain bound to
`c5d4ce3e8cb8af4b4c459d67d63427e3c15918c7` in `build/tui-runtime-50-full/`.
The report SHA-256 is
`1c1b3e207738297feb7db66d2a5a64988fb2cc271eb88a36f91f9ca3ec5e070f`.
[PR #50](https://github.com/MrPunyapal/TinyBuilder/pull/50) landed as
`a787514ac8c78e94f4ef706b8faa759f17eaf43d` with the same tree as that candidate,
`464b09f76bfe2b6f5fee9486cb0fe5922d20b21a`. The original report identity stays
with the candidate.

### Reproducing the historical checks

Use Python 3.11+ and a clean, full-history checkout with cached locked crates.
Run `python -m benchmarks.runtime_contract build/<fresh-name> --full` and
repeat with `--validate` on the same checkout and host. Retain the logs.
Check `acceptance/audit_cargo.py` separately with its authorized OSV query.
All results concern model-free controls, including reproduced limitations.
Strict qualification paused before construction. Its
[operator gates](research/2026-12-15-review-corrections.md) still apply to
that path. Any future development experiment requires separate review and
authorization under the [proposed roadmap](PROJECT_STATUS.md#actual-coding-intelligence-v1-proposed).

## Original implementation ledger and checks

Based on `d509cc202b163d0cee3ded35c600c08865c65733`. Implementation
`bea88f53dcaf971606e2c8afe5227d7c3362e520`. No dependency on PRs 46–49.
Windows x64, rustc 1.96.1, Cargo 1.96.0, Python 3.12.14 for development tests.

| Local observation | Baseline | Foundation |
| --- | --- | --- |
| Locked release executable, bytes | 4,790,784 | 4,996,608 |
| Warm `doctor --project rust` wall time, ms | 32.66 median (26.53–63.59) | 45.60 median (28.02–68.70) |
| TUI idle before inspection | unavailable | 8,101,888 bytes working set, no CPU increment observed over 5 s |
| 1,000 alternating insert/delete events and 100×30 buffer draws after warmup | unavailable | 119.4 ms total |

Each startup series used one warmup then 21 PowerShell `Measure-Command` calls
including process creation, project check, output discard and exit. Independent
runs on a shared host are noisy. The idle sample uses `Get-Process` CPU and
WorkingSet64. Neither measures first paint, terminal I/O latency or long-run
CPU. Collect interleaved, repeated per-platform distributions and maximum
history redraws before setting regression budgets.

From `rust/` run `cargo test --all-targets --frozen` (134 passed, one
manual timing ignored), `cargo build --release --frozen --bin tinybuilder`
and `cargo test --release --frozen --bin tinybuilder frame_baseline -- --ignored --nocapture`.
The [session tests](../rust/tests/application.rs) and [buffer tests](../rust/src/tui/tests.rs)
cover denial, late results, size limits, escape handling, navigation and resize.
Windows isolated pseudo-terminal probes exercised startup, `/cat PRODUCT_VERSION`,
`/status`, `/quit` and idle Ctrl+C. A first probe showed CRLF noise, corrected
and rechecked. A follow-up Windows probe verified Esc cancellation and cursor and Ctrl+C mode restoration. The pseudo-terminal translated LF to Enter, so F2 provides an explicit newline key. The measurements above precede that shortcut change. Verify real keyboards, paste, resize, injected I/O failure and
panic recovery on each platform before release. CI compilation alone cannot
qualify these.

Root checks used `python -m unittest discover -s tests -v` (310 passed,
two skips for missing Laravel dependencies and POSIX-only coverage),
`python -m unittest discover -s acceptance -v` (37 passed), compileall,
Python doctor, guidance validation and `acceptance/audit_cargo.py`. Initial
Python run had 25 Git fixture errors from inherited empty configuration values.
Rerun with `GIT_CONFIG_COUNT=0` scoped to the test process passed. No inference,
packaging, evaluator qualification or change to the [release gates](RELEASE_0_1.md).
