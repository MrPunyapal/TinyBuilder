# Evaluator and runtime readiness plans

2026-12-08. Design note prepared on the isolated branch codex/runtime-readiness-plans. It records recommendations from the existing TinyBuilder Phase 3 Sandbox & Portable Evaluator and Release Engineering v0.1 Qualification conversations. It does not claim fresh security qualification or current-source validation.

## Task 8 — Portable evaluator

### Evidence boundary

The existing Phase 3 review reported PR #28 head 50c5af833f5a11ac67264594f892a3d6147cb6f0, Wasmtime and Wasmtime-WASI pinned to 48.0.11, a committed lock, zero OSV matches at the recorded scan, 36/36 trusted controls across Linux x64, Windows x64, and macOS ARM64, and 21/21 Rust test executions. Those results are historical evidence and were not refreshed in this assignment. The currently fetched main is dd9a2ee248817927597a044a595e498a5045301c; current-main reconciliation remains unverified.

Candidate admission remains denied. Outer containment remains unqualified. Hosted CI and a same-user worker do not establish hostile-code containment.

### Readiness sequence

| Priority | Control | Deterministic acceptance evidence |
| --- | --- | --- |
| P0 | Reconcile reviewed PR #28 with current main | Exact ancestry, evaluator tree and lock comparison, workflow and oracle review, fresh applicable CI |
| P0 | Dependency provenance | Reject missing/stale lock and checksum mismatch; locked offline build; fresh advisory scan and exact dependency/runtime identities |
| P0 | Licensing | Complete per-target dependency, license, exception, notice, and redistributed artifact inventory |
| P1 | Minimal WASI host authority | Inspect actual linker imports and signatures; enforce an exact allowlist with negative controls |
| P1 | Deadline semantics | Deterministic before/at/after deadline tests, kill/exit races, no late success, clear timeout attribution |
| P1 | Bounded IPC | Size and size-plus-one, duplicate keys, positional payloads, partial/trailing frames, stalled readers/writers, explicit infrastructure failures |
| P1 | Reader lifecycle | Prove reader termination after stalls, overflow, cancellation and worker exit; uncertain cleanup blocks execution |
| P2 | Process-tree cleanup | Parent/child/grandchild fixtures across normal completion, timeout and cancellation; independently verify zero survivors |
| P2 | Whole-worker resources | Enforce OS-level CPU, memory, output, disk byte and inode limits; bounded stop and residue audit |
| P3 | Per-platform containment | Filesystem/network canaries, credential denial, path alias handling, and qualification of the exact artifact per OS |

P0–P3 are sequencing labels, not severity rankings. No security gate may be waived for candidate admission.

### Recommended next steps

1. Reconcile PR #28 with current main and preserve its source, lock, oracles, and historical failures.
2. Close dependency provenance and licensing.
3. Harden imports, deadlines, IPC and reader shutdown with remote deterministic tests.
4. Prepare model-free process and platform harnesses.
5. Request explicit owner and infrastructure approval only when an OS-specific containment or whole-process resource test requires it.
6. Obtain independent security review before reconsidering candidate admission.

No evaluator source was changed, no tests or candidates were executed, and no personal-machine provisioning was performed for this plan.

## Task 9 — Real llama.cpp runtime qualification

### Existing evidence and limits

Historical release research reported cross-platform native CI and packaging, verification of pinned llama.cpp b6500 archives, listener ownership regression tests, and an embedded runtime manifest digest. This does not establish v1 runtime compatibility, race-free connection ownership, clean-machine behavior, or real inference.

The historical exact two-fact evaluation reported 0/10 and live edit proposals reported 0/3. Windows developer-machine startup was reported as 27 ms for Rust versus 291 ms for Python, and file search as 115 ms versus 524 ms. These measurements were not independently reproduced here and do not measure model loading, inference latency, token throughput, resident memory, or process-tree memory. Historical b6500 archive sizes were 13,992,302 bytes for Windows x64, 10,699,243 for macOS ARM64, and 12,754,315 for Linux x64.

References: [historical release audit](https://github.com/MrPunyapal/TinyBuilder/blob/4f04c503cbbdfc3e828192a9edb73566150925b1/docs/research/2026-11-26-release-audit.md), [runtime ownership research](https://github.com/MrPunyapal/TinyBuilder/blob/4f04c503cbbdfc3e828192a9edb73566150925b1/rust/src/runtime.rs), [process ownership research](https://github.com/MrPunyapal/TinyBuilder/blob/4f04c503cbbdfc3e828192a9edb73566150925b1/rust/src/process.rs), and [pinned b6500 source](https://github.com/ggml-org/llama.cpp/tree/a7a98e0fffed794396b3fbad4dcdbbc184963645).

### Qualification stages

| Stage | Scope | Evidence required |
| --- | --- | --- |
| A — Static contract and provenance | Freeze TinyBuilder commit/binary, runtime commit/binary/libraries, OS/architecture, protocol, tokenizer/template, model identity and resource policy | Exact hashes and build/configuration identities; no silent substitution |
| B — Deterministic transport contract | Mock health, properties, model alias, chat completions, streaming framing, errors, malformed/oversized bodies, authentication and cancellation | Exact typed outcomes; malformed or incomplete responses never become successful actions |
| C — Native lifecycle controls | Model-free trusted process fixtures for startup failure, exit, timeout, cancellation, repeated launch and foreign process safety | Owned descendants and listeners terminate within the approved bound; unrelated processes remain untouched |
| D — Actual runtime compatibility | Launch selected llama.cpp revision and verify authenticated ownership, endpoints, real response framing, tokenizer/template and cancellation | Exact binary identity, owned listener, bounded complete responses, reconciled tokenizer usage and cleanup |
| E — Real model qualification | Access an explicitly approved existing model and compare fresh and resident runtime sessions | Model hash/license, unchanged oracle, paired results, complete failure denominator, token/RAM/latency evidence |

Stages D and E were not run. Even a model-free llama.cpp launch requires separate authorization. Model access, hashing, loading and inference require explicit approval. Environment provisioning, downloads, training, paid services, merges and releases are outside this design.

### Transport, bounds and identity controls

Before any future execution, pin the runtime source revision, executable and libraries, supported endpoints, authentication scheme, tokenizer, chat template and request limits. Verify the actual revision's endpoints rather than inferring compatibility from an OpenAI-style route name.

Freeze byte-level fixtures for valid completions and native tool calls; authentication failures; malformed JSON and invalid types; unsupported finish reasons; truncation; HTTP errors, redirects and disconnects; alias mismatch; stale and cross-request responses.

For future streaming tests, the existing review proposed these initial test values, which are not approved production defaults: 64 KiB per SSE event, 2 MiB aggregate response, 64 KiB assembled tool arguments, one concurrent request, 180 seconds for startup, 120 seconds for completion, 30 seconds idle between events and 5 seconds for cancellation cleanup. Exact-limit cases should pass; limit-plus-one, malformed events, conflicting IDs and missing terminal events should fail closed. A stream fragment never authorizes an action.

Runtime binary and dependency hashes, process ownership, listener identity, session alias and bearer authentication must be verified before project context is sent. A foreign or replaced listener, unavailable ownership query, changed binary, or unexpected network destination must fail closed. A token or random alias does not prove listener ownership or remove a time-of-check/time-of-use race.

### Token and context accounting

Use the selected model's actual tokenizer and exact chat template, including system/user messages, tool schemas, separators, generation suffix, prior tool results and per-turn overhead. Recount after each tool result and enforce:

prompt tokens + completion reservation + overhead <= effective runtime context.

Compare local counts with runtime-reported usage and explain any special-token or caching differences. Reject identity mismatch and over-context requests before inference. Character counts and percentage tolerances are not token qualification.

### Lifecycle, cancellation and resources

Test cancellation before connection, during startup, prompt evaluation, streaming, partial tool-call assembly and immediately before completion. No action may follow cancellation, no stale response may be reused, and no owned process may survive. Closing an HTTP connection alone does not prove inference stopped. If server-side cancellation cannot be verified, a future approved policy may terminate the owned runtime and invalidate the resident session.

Measure the full TinyBuilder/runtime/supervisor process tree, not model file size. Record storage separately from baseline, loading, readiness, prompt evaluation, generation, cancellation, idle and shutdown memory. Capture time-aligned peak RSS or working set, PSS/private memory where available, and surviving processes, handles and listeners. No validated memory ceiling or throughput target exists yet.

For preliminary fresh-versus-resident characterization, the Release Engineering review proposed at least 30 paired requests per platform, identical runtime/model/tokenizer/template/sampling/context settings, and separate warm-up records. Preserve every failure. A fresh process does not guarantee a cold operating-system page cache. Resident operation additionally needs cross-task contamination, accounting, cancellation and cleanup controls.

### Prerequisites and stop conditions

Before existing-model access, require explicit approval for the named model and local path, verified model hash/provenance/license/format, compatibility with the selected runtime, exact tokenizer/template, passed deterministic transport and lifecycle controls, approved resource budgets, disposable synthetic fixtures, unchanged evaluation oracles, predeclared sampling/engine/stop conditions, and no implicit downloads or network fallback.

Stop on integrity mismatch, uncertain ownership, unbounded execution, cancellation failure, orphan processes, unexplained tokenizer discrepancies or unauthorized resource use. Preserve failures instead of weakening gates.

### Disposition

Design work is complete; current v1 implementation compatibility is unverified. Tokenizer/streaming and native lifecycle qualification remain open. Fresh-versus-resident comparison was not run. Model qualification is not authorized, training readiness is not established, and public release readiness is not established. The smallest next authorization is a narrowly scoped deterministic runtime-contract and mock-transport task without child processes, model access, inference, or environment provisioning.
