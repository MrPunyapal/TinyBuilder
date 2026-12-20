# Native coverage and Python retirement gates

The [draft migration](research/2026-12-20-native-tooling.md) supersedes the
development commands below. The original mapping remains useful for review.
Python sources are under [archive/python](../archive/python/README.md).
See [native tooling](../tooling/README.md) for current checks.

## Historical inventory

Snapshot at `a787514ac8c78e94f4ef706b8faa759f17eaf43d` including the
[terminal foundation](NATIVE_TUI.md). The native executable runs without
Python. A source build uses Cargo. The Python 3.10+ prototype declares no
runtime dependencies and uses setuptools 68+ to build. Its `tinybuilder`
script in [pyproject.toml](../archive/python/pyproject.toml) shares the native command name.
Use the native binary path. The [combined qualification runner](../archive/python/benchmarks/runtime_contract.py)
requires Python 3.11+. Keep it reproducible during native migration.

The inventory counts all 203 tracked `*.py` files, including tests and
historical scripts. Recheck with `git ls-files '*.py'`. Prefixes below are
[P](../archive/python/tinybuilder) for `tinybuilder/` (32), [R](../rust/src) for `rust/src/`,
[X](../rust/examples) for `rust/examples/`, [B](../benchmarks) for `benchmarks/`
(64) and [A](../acceptance) for `acceptance/` (18). Remaining files are in
[tests](../archive/python/tests) (65), [packaging](../archive/python/packaging) (21), [.agents](../.agents)
(2) and [rust/benchmarks](../archive/python/rust/benchmarks) (1). All 14 [workflow files](../.github/workflows)
reference Python or Python sources, including manual and historical lanes.
These are development dependencies, not imports in Rust.

**Classification** — N = native supported read-only surface, E = native
experimental, P = Python-only behavior, H = historical research, Ø = absent.
Supported scope does not confer release qualification. S/M/L indicate
local changes, cross-module work and work needing independent qualification.
Each row proposes a gate before retiring the corresponding Python role.
Require owner review for new dependencies, policy changes and cutover.
Keep the original source revisions, failed runs, oracles and rollback paths.

## 1. Keep the distributed path Python-free

| Existing behavior and status | Native reuse and gaps | Compatibility and acceptance gate | Effort and prerequisite |
| --- | --- | --- | --- |
| P/`__main__.py`, `cli.py`, `ui/guided.py`, `application/{session,worker,agent_backend}.py` | N R/`main.rs` line app and scripts, E `application.rs` and `tui/`. Managed install, worker and model sessions differ. | Exercise first run, redirected CLI, help, EOF, cancellation and cleanup on each OS without Python. Reject unsupported flags. Require a reviewed command mapping before retiring the script. | M, terminal acceptance and owner CLI decision |
| P/`context.py`, `tools.py` read/list/search | N R/`project.rs`, `context.rs`, E `context/multi_region/` and X/`retrieval_lab.rs`. Python summaries, ignore, UTF-8 and truncation rules differ. | Compare paths, spans and incomplete flags on shared fixtures. Keep stronger path, link, secret and binary denials. Require explicit review of differences before sharing a new adapter. | M, frozen retrieval corpus |
| P/`agent.py`, `model.py`, `protocol.py` | N R/`agent.rs`, `grounded.rs` and `runtime.rs`. E opt-in strict JSON. Python arbitrary endpoints and schema profiles have no general native equivalent. | Replay malformed, duplicate, unknown, fenced and oversized responses. Keep native calls and strict opt-in separate. Require unchanged genuine-read 10/10 oracle under separate authorization. | L, protocol and live qualification approval |
| P/`runtime/*.py`, `models/*.py`, `application/{install,managed}.py` | N R/`runtime.rs`, `loopback.rs`, `process.rs` supervise pinned local CPU runtime. P catalog downloads, resume, managed installation and switching. | Test inventory tampering, endpoint ownership, key isolation, timeout, child-tree exit and interrupted installs. Keep explicit existing-file selection until clean-host proof. | L, separate runtime review, network and model consent |
| P/`memory.py` and CLI memory commands | P SQLite preferences. Ø native store. | Round-trip existing project keys and delete in fixtures. Require isolation and migration rollback. Only explicit memory commands may persist preferences. Never store transcripts, web or MCP content. | M, schema and storage approval |

## 2. Retain restricted prototypes until security gates pass

| Existing behavior and status | Native reuse and gaps | Compatibility and acceptance gate | Effort and prerequisite |
| --- | --- | --- | --- |
| P/`tools.py` writes and `application/approvals.py` | E R/`project.rs` patches, `grounded.rs` proposals, `multi_edit.rs` virtual workspace, `workbench.rs` and X/`agent_lab.rs`. Ø supported write path. | Compare diffs and stale preimages. Reject symlinks, partial batches, changed scope and replay. Require independently verified apply/rollback and one human decision per action. | L, containment and mutation approval |
| P/`tools.py` command runner, `external_env.py` | P opt-in execution. R/`process.rs` only supervises the runtime. Ø supported general runner. | Exercise exact argv, environment, timeout, descendant and ignored-file controls. Require isolated Pest/PHPUnit outcomes and distinguish infrastructure faults. Do not port unrestricted exec. | L, qualified evaluator and per-command approval |
| P/`mcp.py` and CLI client | E X/`delegated_inspection.rs` and `delegation/worker.rs` plus phase52/phase53 experiments. Ø product server or live Codex/Claude adapter. | Test handshake mismatch, hostile frames, cancellation, scope and missing Boost (`php artisan boost:mcp` in an existing Laravel app). Require bounded, transient outputs and separate peer/tool approval. | L, transport review and live integration consent |
| P/`application/worker.py`, B/`scripted_session*` and `transport_evidence.py` | E X/`matched_proposal_eval.rs`, `support/{scripted_session,mock_transport}.rs` and lab delegation. Ø shared resident scheduler. | Replay callback order, budgets, failure and cross-session leakage. Require single-session equivalence and measured gains over direct inspection before scheduling. | L, qualified runtime and concurrency review |

## 3. Replace development dependencies last

| Existing behavior and status | Native reuse and gaps | Compatibility and acceptance gate | Effort and prerequisite |
| --- | --- | --- | --- |
| B/`evaluate.py`, `compare.py`, `laravel_pilot.py`, `pilot_protocol.py`, `workflow_slm.py`, `*_case.py`, `coding*.py`, `contained*.py`, `qualify*.py`, `public_*.py`, `rust_patch_validation.py` | P orchestration. E X/`laravel_pilot.rs`, `diagnose_*.rs` and `grounded_lab.rs`. | Match disposable worktree creation/cleanup, exact oracle, seeded failure, reference pass, wrong fix and infrastructure outcomes using trusted controls. Preserve disabled legacy execution. | L, evaluator isolation and corpus approval |
| B/`identity.py`, `matched_proposal_eval.py`, `evidence_lanes.py`, retrieval, excerpt, region, declaration and PHP case/measurement families, `rust/benchmarks/compare_files.py` | E X/`file_bench.rs` and retrieval labs. H B/`diagnostics/` and `results/`. P report generation and validation. | Differential replay of frozen hashes, denominators, missing observations, negative controls and timing methodology. Require equivalent verdicts before switching CI. Keep historical scripts with evidence. | M, frozen schemas and source IDs |
| A/`verify.py`, `windows_acceptance.py`, `qualify_packaged_read.py`, `runtime*_evidence.py`, `dependency_evidence.py`, `audit_cargo.py` and tests | E X/`qualify_read.rs`, N runtime verification. P archive, OSV and report checks. | Compare known-good, tampered, stale, incomplete and mocked reports. Fail closed on missing checks. Preserve exact oracle and clean-host requirements. | L, independent evidence review and owner-approved qualification |
| A/`package_native.py`, `packaging_checks.py`, `packaging/{linux,macos,windows/verification}/`, `MANIFEST.in`, setuptools | N Rust binary. P native staging, notices, archive checks, older launchers and Python wheel/sdist. | Verify hashes, permissions, loader paths, archive traversal denial, no weights, clean offline install/removal and notice completeness. Retire duplicate launchers only after signed-off parity. | L, platform, packaging and release consent |
| `tests/*.py`, `.agents/{check_guidance,test_check_guidance}.py`, `.github/workflows/*.yml` | N Cargo tests and `rust/tests/release_cli.rs`. P guidance, Python QA and CI control drivers. | Run paired checks for guidance links, negative fixtures and all supported targets. Preserve branch protections, locked MSRV builds and failure reporting. Remove Python setup job by job after parity. | M, preceding gates and maintainer CI review |
| [training](../training)/`soup.yaml` and sample traces | H optional Soup research. Ø product training. | Keep separate. Require baseline failures, licensed data, schema validation and independent held-out evidence before any experiment. | S to isolate, separate training and compute approval |

The two additions since the 201-file inventory are
[the runtime qualification runner](../archive/python/benchmarks/runtime_contract.py) and
[its tests](../archive/python/tests/test_runtime_contract.py). Both remain Python development
tools. Before retiring either, require native parity on exact source checks,
historical and combined report validation, named discovery, log tampering and
negative controls. Keep construction and launch authorization separate.
