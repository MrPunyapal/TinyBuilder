# Runtime qualification ledger, 2026-12-14

**Hold standalone preview.** The harness can exercise real TinyBuilder client code using a
trusted test process. It cannot authorize inference. See the [shortlist and conditional
request](2026-12-14-runtime-smoke.md). The first outstanding task is to review the completion
and cancellation defects below and design a bounded, independently monitored smoke driver.

## Inventory and decisions

Remote main was `d509cc202b163d0cee3ded35c600c08865c65733`, PR 45 after PR 44,
five successful workflows, no open PRs. The original checkout at `2a71515` had four modified
and eight untracked entries. It and the other eleven existing worktrees were left alone.
The 35 local branches counted after isolation include `codex/runtime-contract`.
The [December 9 snapshot](../PROJECT_STATUS.md) described the earlier PR 44 merge.
This review follows [AGENTS](../../AGENTS.md), the [release contract](../RELEASE_0_1.md),
[clean-machine criteria](../CLEAN_MACHINE_ACCEPTANCE.md) and the
[December 8 plan](2026-12-08-evaluator-and-runtime-readiness.md).
Use the [draft PR and head checks](https://github.com/MrPunyapal/TinyBuilder/pulls?q=is%3Apr+head%3Acodex%2Fruntime-contract)
for final revision and CI evidence. Workflow results must match that revision.

| Task | Disposition | Acceptance evidence or blocker |
| --- | --- | --- |
| 1 | Reconciled | Baseline above. No overlapping open work. |
| 2 | Implemented | One offline command below, new output directory per attempt. |
| 3 | Audited | Source and test matrix below. Production review needed. |
| 4 | Implemented | 18 named Rust controls and 5 Python groups. Mock and process outcomes separate. |
| 5 | Partial | Synthetic pin, manifest and dependency tests. Real app, GGUF, license review and template binding pending. |
| 6 | Partial | Authenticated fixture, wrong key, alias, framing and sanitation. Streaming unsupported. |
| 7 | Partial | Exact byte counts, mock usage and overflow controls. No tokenizer observation. |
| 8 | Partial | Readiness, stalled reads and simulated deadlines. No product cancellation contract. |
| 9 | Partial | Owned process and socket checks. Tree measurement and hard containment unqualified. |
| 10 | Researched | Three publisher artifacts compared. Test the existing 1.5B first if verified. |
| 11 | Prepared | Stages A to C controls and D to F plan in the packet. D needs separate approval. |
| 12 | Verification | Local logs and draft PR checks. Preserve failed attempts and compare commit IDs. |

Keep strong direct inspection. [5.1](2026-12-09-delegated-inspection.md) scored 12/12
both ways with more duplicated evidence under delegation. [5.2](2026-12-09-efficient-evidence-delegation.md)
confirmed 22/24 and 4/4 abstentions. Neither format reduced payload.
[5.3](2026-12-09-phase53-pilot.md) retained direct 20/24, 27 calls, 12,007 projected bytes,
structured 19/24, 31, 14,936 and routing 19/24, 28, 10,230. Six abstention controls passed.
Keep the t16 regression. Leave the portable evaluator deferred and frozen fixtures untouched.
The [release audit](2026-11-26-release-audit.md) includes earlier 0/10 reads and 0/3 proposals.
A later host-specific 10/10 does not qualify this source.

## Replay

Use Python 3.10+ with full Git history and cached Rust dependencies, from the clean reviewed
checkout. This command deliberately rejects changes outside the ten review paths relative to
the base. Reconcile the allowlist explicitly for later reviews. Use fresh ignored directories.
No dependency installation, historical source execution, model files or external services are needed.

```text
python -m benchmarks.runtime_contract build/controls-1
python -m benchmarks.runtime_contract build/controls-1 --validate
python -m benchmarks.runtime_contract build/full-1 --full
python -m benchmarks.runtime_contract build/full-1 --full --validate
```

[Runner](../../benchmarks/runtime_contract.py) lines 138 onward bind the case set, expected
test outcomes and platform to the source commit. Each test checks the explicit inner result.
A pass on a characterization test means the defect reproduced. `report.json` contains synthetic
counts, IDs and typed omissions. Validation rejects missing, duplicate, changed or stale rows
and any promotion to runtime, model or semantic evidence. It verifies structure, not authenticity.
Review the separate local logs. Never publish raw host logs. Missing test markers and runner
errors block replay independently of assertion failures. The full option runs locked offline
all-target Rust, Python discovery, acceptance, compileall, doctor and both guidance checks.
[Historical verification](../../benchmarks/evidence_lanes.py) checks retained archives and
source identities. Both preserved report copies matched 245,001 bytes, SHA-256
`864d6bc638f3348aff3b682dece8ac6e720e39c9f09edaa3b98b8fc20481bf0c`,
330 trials, null semantic correctness and zero observations. The read oracle,
dependencies, product CLI entry points and Phase 5 reports have no diff.

## Requirement, source and test matrix

Line numbers refer to this branch under [rust/src](../../rust/src).
R = [runtime.rs](../../rust/src/runtime.rs), L = [loopback.rs](../../rust/src/loopback.rs),
P = [process.rs](../../rust/src/process.rs), T = [runtime_contract.rs](../../rust/src/runtime_contract.rs),
H = [http_contract.rs](../../rust/src/http_contract.rs). The only non-test code change extracts
`ready_until` and preserves the 180 s caller value.

| Area | Status | Source and test or evidence gap |
| --- | --- | --- |
| Selection | Implemented, insufficient tests | main.rs 76-83, 130-134, 239-254. App searches adjacent runtime or prompts. Chat and grounded require explicit paths. CLI regression tests in rust/tests/release_cli.rs. |
| Runtime identity | Tested in part | R19-134, 330-361, T307. Exact platform, CPU, archive, file inventory and hashes. b6500 inspection only. b12359 alone may infer. Embedded manifest digest optional for source builds. Trusted root still required. No open-to-exec substitution guarantee. |
| Model identity | Insufficient | R135-143 canonicalizes then checks regular file, extension and magic. No publisher, digest, size, license, template or tokenizer check. Python check_fixture and test_identity reject typed synthetic changes only. |
| Launch | Tested in part | R165-174, 216-255, 320. Private IPv4 port selection releases reservation before spawn. Cleared environment, fresh key and alias, CPU, offline, disabled agent, UI and MCP proxy. T215 covers missing child and normal exit. No llama.cpp launch. |
| Readiness | Tested | R256-285, T12-214. 503 retry, 200, denied missing and bad credentials, authenticated properties and model list. Permissive auth and wrong alias fail. Health checks status only. Any matching alias suffices among possible alternatives. |
| Ownership | Tested on fixtures | P69-82, 132-244, 312-356, 408-452. L92-115 verifies established server tuple before secrets. Foreign connection received zero bytes. Negative probes carry no secret. Ownership is sampled, never assumed atomic. |
| Wire format | Tested | L9-115, H27-114, T163, T287. POST replaces alias. 256 KiB request after serialization, 32 KiB header and 2 MiB body. JSON with length only. Invalid JSON, duplicate length, oversized data, early EOF, 302, 401 and partial stalls fail. No response body in error. |
| Completion | Defective for strict qualification | L89, R197-212, 291-298, 304, H85, T244. Duplicate JSON keys collapse. First choice with stop or tool_calls and any message object suffices. Response alias, choice count, role, totals and correlation lack strict checks. Length and filter are incomplete. Separate action validation in agent.rs 30-61, 217 remains mandatory. |
| Context | Insufficient | agent.rs 78-100, grounded.rs 24-57, R216-224. Chat reserves 1,024 output tokens. Grounded selection reserves 128. Evidence limit 64 KiB across up to four files. Product start has no explicit context. Lab accepts 2,048 to 8,192. No preflight tokenizer or post-turn reconciliation. |
| Time limits | Insufficient | L20, 64-115, R259-295, T201, H91. Health 500 ms, protected probes 5 s each, connect and peer verification up to 2 s each, completion 120 s. Readiness checks deadline between iterations only. Last read, parsing, ownership and repeated writes may finish late. No final acceptance fence. |
| Cancellation | Unsupported in product | H117, T263. Both-end shutdown or owner drop interrupts a fixture. Python logical traces cover before request, repeat, partial, late and shutdown cancellation. No proof inference stops on disconnect. |
| Cleanup | Tested in part | P6-124, 359-393, 455-505, T124-242, T263. Check listener release after repeated launch, refusal and timeout. Parent exit stops heartbeat. Drop waits up to 5 s, diagnostics only on uncertainty. No structured cleanup result. |
| Full tree and performance | Historical or blocked | Existing host measurements in release audit. No current hard resource enforcement, clean-host proof, real TTFT or cross-platform model observation. |

### Pinned upstream comparison

Use [b12359 routes](https://github.com/ggml-org/llama.cpp/blob/b1b770d90d94cad9e9ea5b993bdbc383a522fb28/tools/server/server.cpp#L174-L210),
[API key checks](https://github.com/ggml-org/llama.cpp/blob/b1b770d90d94cad9e9ea5b993bdbc383a522fb28/tools/server/server-http.cpp#L338-L390),
[response writer](https://github.com/ggml-org/llama.cpp/blob/b1b770d90d94cad9e9ea5b993bdbc383a522fb28/tools/server/server-http.cpp#L770-L790),
[completion serialization](https://github.com/ggml-org/llama.cpp/blob/b1b770d90d94cad9e9ea5b993bdbc383a522fb28/tools/server/server-task.cpp#L357-L450)
and [server reference](https://github.com/ggml-org/llama.cpp/blob/b1b770d90d94cad9e9ea5b993bdbc383a522fb28/tools/server/README.md).
Public GET `/health` returns 503 while loading and 200 when ready. With `LLAMA_API_KEY`,
GET `/props` and `/v1/models` require authentication. Invalid keys give 401.
TinyBuilder also accepts 403 as denial. Only send bearer credentials after checking the socket.
POST `/v1/chat/completions` accepts messages, model, temperature, seed, max_tokens and stream.
Responses can include timings, IDs, usage, cached prompt details, choices, content and native
tool calls. The native client rejects chunked bodies, compressed responses and SSE even where
the server supports them. Exact HTTP library framing remains unobserved on this build.
The [prior mock](../../rust/examples/support/mock_transport.rs) lines 136-213 uses a private
length frame and request ID. Keep its fragmentation, stale-response, cumulative budget and
session controls. It supplies no HTTP interoperability evidence.

### Accounting and process boundaries

[Python controls](../../tests/test_runtime_contract.py) exercise exact request fit and overflow,
Unicode, multiple observations, missing or inconsistent usage, truncation and completion
exhaustion. The synthetic request with alias `fixture-alias` is 147 UTF-8 bytes, SHA-256
`c5cb4322f2cdc1c899f71b8c77c6e13fc3c2ed91e7c73c8540b325faba063395`.
Changing to the runtime alias changes bytes. Never convert these counts to tokens.
For every future turn count system text, prior messages, tool schemas and results,
separators and generation suffix with the exact tokenizer. Keep mock units, server usage,
reasoning details and independently tokenized counts distinct. Include template overhead
once. Reject overflow before inference and unexplained discrepancies after it.

Windows x64 creates the child suspended, attaches a kill-on-close Job and resumes.
Linux x64 checks process groups and procfs socket inodes. macOS ARM64 checks groups via
lsof, whose own subprocess has no explicit deadline. Unix uses a shell supervisor with
stdin EOF and group TERM then KILL. Group escape, PID reuse and unrelated helper processes
need separate review. Null output bounds child diagnostics but hides launch errors.
Test helpers do not establish arbitrary descendant containment. For Unix measurement use
monotonic process snapshots with start identities, Linux RSS and smaps_rollup PSS where
permitted, macOS resident and physical footprint plus CPU deltas where available.
Record inaccessible data as missing. See the [Windows protocol](2026-12-14-runtime-smoke.md).
No host provisioning or changes to enforcement policy.

### Local attempts and handoff

- Initial compile preceded the second test module and failed on its missing file.
  The first 10-test run then failed ownership in completion and a focused retry failed
  identity probing. The accepted Winsock fixture socket inherited nonblocking mode.
  Explicit blocking reads with bounded timeouts resolved the premature close.
- Client-only shutdown passed once and missed the 3 s bound on repeat. Keep this negative
  finding. A two-sided close and separate owner termination control passed. Three successive
  13-test runs passed, including the helper entry. No client-only guarantee.
- At `886095cef029af5927080e6deabd062849ef7e45`, 23/23 selected controls passed
  and the saved report validated. Full Rust passed 139 tests. Python ran 317 with 25 errors
  and two skips. Git initialization failed with missing `GIT_CONFIG_VALUE_0` in fixture
  children. Three targeted tests passed after isolating injected Git configuration for
  the test process only. Use a clean process environment for full replay.
  Acceptance discovery passed 37 tests and guidance passed six.
- After adding the shared request digest, the focused Rust round trip and five Python
  groups passed. Compare final full verification and per-platform jobs on the draft PR.
  Review parser ambiguity, late acceptance and cancellation before any further authorization.
  No changes to training, release gates, paid services or user preferences.

## Independent review of cd4c753fe9bc7befddf06075543b07d9fa2ab76d

All ten blobs matched the checkout. Nine workflows covered the original head.
The native matrices exercise the Rust controls, Python discovery runs the unit
groups and the historical lane verifies archives. CI did not validate a full
local report or qualify the simulated token counts.

- Reproduced completion without request and duplicate acceptance in
  benchmarks/runtime_contract.py:114-136. The corrected simulation requires
  one request and one completion. Cleanup is a separate disposition.
- Lines 166-205 made full and focused records indistinguishable and permitted
  arbitrary edits to two product sources by filename. Schema 2 requires the
  selected suite and pins the reviewed Git blobs. Old reports remain historical.
  Report shape and a local commit cannot authenticate the executing machine.
- rust/src/runtime_contract.rs:63-86 checked only the first credential and
  did not check every verb. Lines 153-159 treated any connect error as proof
  of release. Require one or zero expected credentials, the expected method
  and explicit connection refusal. Synchronize the reader before owner drop.
  This cannot prove the thread was inside the kernel or that descendants exited.
- The extraction at runtime.rs:256 retains the caller budget. It does not
  enforce final acceptance. Duplicate JSON, permissive completion parsing,
  missing tree evidence and the client-only shutdown failure remain deliberate
  characterization findings. Keep them visible and isolate stricter policy
  in the subsequent experiment. No production parser or ownership change.

The new explicit refusal check failed five of nine runtime tests at a
2 s probe limit on Windows. Allowing 4 s for the separate refusal probe
confirmed release in all nine tests. The 5 s owner drop budget is unchanged.
All five Python groups passed. This diagnostic is separate from the
experimental driver's end-to-end cleanup deadline.
