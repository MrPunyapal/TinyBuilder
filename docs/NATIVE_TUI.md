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
- [Screen guard](../rust/src/tui/screen.rs) rejects pre-existing raw mode.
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
registry packages from 130 to 196 across targets, with no previous versions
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

## Implementation ledger and checks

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
