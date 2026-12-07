# Portable Evaluator v1 — initial engineering checkpoint

2026-11-28. Implementation branch `lab/portable-evaluator-v1`, based on [ce28337552933a671a95d1ad30baa07cfe7cc2b7](https://github.com/MrPunyapal/TinyBuilder/commit/ce28337552933a671a95d1ad30baa07cfe7cc2b7). Research [PR #25](https://github.com/MrPunyapal/TinyBuilder/pull/25) is draft at [28668ad18da56f812448ad8b11c6177fa1d9e8ed](https://github.com/MrPunyapal/TinyBuilder/commit/28668ad18da56f812448ad8b11c6177fa1d9e8ed). Concurrent [PR #26](https://github.com/MrPunyapal/TinyBuilder/pull/26) at e4471558a55e8cc0475c8ab8d9fc68bb8d008c14 remains independent. The lead maintainer accepted Wasmtime/WASI as a research direction, not a qualified boundary.

## Implemented source / decisions

Stages A/B initial standalone crate: strict typed request/observation/identity/limits, explicit trusted-control scope and unqualified outer record, deny candidate admission by construction, exact worker identity and policy validation on both sides, fail-closed result attribution and supervisor/worker split. Fixed reviewed hand-authored WAT controls; no arbitrary input. See [lab README](../../lab/portable-evaluator/README.md). The 12 controls include positive return, WASIp1 no preopen/path/env/args/socket descriptor, missing host spawn import, positive/negative guest memory, fuel, epoch and native watchdog. These are narrow model-free probes, not the full research security matrix. Failures/blocks are not semantic scores. Guest memory cap two pages, fixed 100,000 fuel, 30-second normal deadline and 5-second ready/sleep watchdog are deliberately tiny proof-of-concept limits, not calibrated Laravel requirements.

Pin Wasmtime and Wasmtime-WASI =48.0.10 (LTS patch with documented Nov 19 Windows path fix); direct dependencies and Rust 1.95.0 pinned. Source-verified tagged workspace/license and upstream advisories, no complete transitive clearance. The separate workflow shares one resolved lock across Windows x64/macOS ARM64/Linux x64; the first resolution is explicitly bootstrap, not reproducible across runs until the lock is reviewed and committed. Review the retained metadata/feature tree and OSV evidence before claiming dependency qualification. No product packaging files, existing Linux evaluator, or benchmark oracle changed.

## Verification status at authoring

GitHub connector read current main/PRs and upstream tagged manifests. Remote container has no cargo or rustc, and direct GitHub DNS failed (git ls-remote). Therefore no local compile or execution was performed. Cross-platform trusted CI is authorized; exact-head results remain pending at authoring. No model-generated code, private data, training, weights, provisioning, or release action. No PHP experiment: no verified exact Laravel-compatible Wasm artifact or authorized runtime environment available. Do not weaken host permissions to make it run.

## Blockers / next action

Obtain the resolved lock from trusted CI, commit exact bytes, review complete advisory/license graph, and rerun locked controls. Correct any compiler/API/test failures rather than relaxing probes. Add reviewed explicit host import allowlist, bounded storage/whole-worker limits and independent outer boundary tests in future scope. A same-user child is not outer containment; only direct child and scratch cleanup are tested. No owner approval for hostile-code execution. A disposable, separately approved environment is necessary for actual native authority/outer boundary tests and later trusted PHP compatibility comparisons requiring it. Ordinary CI remains reviewed controls only; do not invoke candidate paths.

Knowledge maintenance: reviewed applicable implementation, benchmark, maintainer, release and knowledge-maintenance guidance; no change to binding guidance yet. Current skills already demand fail-closed isolation and model-free CI. Propose a backend-specific reusable qualification procedure after this code and evidence are reviewed; do not widen the benchmark skill's approved outer guest requirement. No new skill warranted at this unqualified checkpoint. Keep status reconciliation coordinated with PR #25/#26 and maintainer.

## 2026-12-01 CI repair

[The initial exact-head run](https://github.com/MrPunyapal/TinyBuilder/actions/runs/46119030033)
failed to compile the trusted worker on all three targets. Wasmtime 48.0.10
returns a fallible value from `Linker::get`. The worker now finds the exact
import in the embedded module and uses `try_get_by_import` to check for absence
while propagating lookup errors. The independent instantiation check remains
part of the same existing trusted control.

The committed Cargo.lock is the exact artifact from the resolution job of
that run, SHA-256
`13fb82b0439b59f5ff405943961ceb381bbdcc20f4fdfa2196e6c7cf0dfa7894`.
Reproduce with `cargo test --manifest-path lab/portable-evaluator/Cargo.toml --locked --all-targets`
and check the three hosted control and advisory jobs. Outer containment and
generated-code execution remain outside this checkpoint.


[Linux retest at 245188e](https://github.com/MrPunyapal/TinyBuilder/actions/runs/46708982557/job/142863126483)
compiled and passed 11/12 controls. The watchdog was blocked as an
infrastructure timeout: ordinary controls took 14.5 to 15.1 seconds and the
five-second watchdog completed cleanup at 7.27 seconds without a ready
marker. The supervisor and worker both hash the debug executable as part
of the required identity check. Use a debug-info-free lab development/test
profile to reduce the bytes hashed on runners with embedded debug symbols.
Retain the existing executable identity checks, five-second watchdog,
ready marker, cleanup requirement and original scoring.

## 2026-12-07 remote reproducibility review

Reviewed exact PR #28 head [271eb3d6f0dc551d8323244db97447321253d2ec](https://github.com/MrPunyapal/TinyBuilder/commit/271eb3d6f0dc551d8323244db97447321253d2ec). The [trusted-control run](https://github.com/MrPunyapal/TinyBuilder/actions/runs/46710237468) succeeded for resolution, all three platform control jobs and advisory evidence. Resolution logged the same lock SHA-256 recorded above. This is hosted trusted-control evidence, not a clean-host or hostile-code qualification, and successful advisory collection alone is not comprehensive clearance. Historical compile and watchdog failures above remain evidence.

The workflow still permitted bootstrap resolution on a missing Cargo.lock even after the lock was committed. Remove that fallback: require a tracked, nonempty lock identical to HEAD before use and verify it remains unchanged after locked commands. Each platform and advisory job uses its own exact-head checkout rather than overwriting the lock from a resolution artifact. Retain the lock, metadata, feature tree and audit artifacts for review. The change is limited to CI and documentation; pins, trusted probes, timeouts, scoring and existing Laravel/read oracles are unchanged. Exact-head follow-up CI is required; no new test result is claimed here. A complete transitive license/advisory review and separately approved outer isolation remain open. No model inference or candidate execution is authorized.

Knowledge maintenance: the current implementation, maintainer, benchmark and knowledge-maintenance skills already require exact evidence, locked tests and containment. No new skill or binding policy change is needed for this correction. Coordinate status refresh with the maintainer; do not edit shared main or concurrent branches.
