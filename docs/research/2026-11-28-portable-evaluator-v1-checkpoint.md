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

## 2026-12-07 — security patch and source-review follow-up

Starting exact head [795eaa2eaa579148fb31eeda3e260c631999a6f9](https://github.com/MrPunyapal/TinyBuilder/commit/795eaa2eaa579148fb31eeda3e260c631999a6f9). [Run 47758955341](https://github.com/MrPunyapal/TinyBuilder/actions/runs/47758955341) passed resolution and all three trusted-control jobs, but [advisory evidence](https://github.com/MrPunyapal/TinyBuilder/actions/runs/47758955341/job/146428803953) failed with exit 1 and 14 matches, all reported against wasmtime 48.0.10. Agent guidance, Python and native deterministic checks passed. Do not suppress findings or treat historical controls as new-head evidence.

- [RUSTSEC-2026-0633](https://rustsec.org/advisories/RUSTSEC-2026-0633.html)
- [RUSTSEC-2026-0634](https://rustsec.org/advisories/RUSTSEC-2026-0634.html)
- [RUSTSEC-2026-0635](https://rustsec.org/advisories/RUSTSEC-2026-0635.html)
- [RUSTSEC-2026-0636](https://rustsec.org/advisories/RUSTSEC-2026-0636.html)
- [RUSTSEC-2026-0637](https://rustsec.org/advisories/RUSTSEC-2026-0637.html)
- [RUSTSEC-2026-0638](https://rustsec.org/advisories/RUSTSEC-2026-0638.html)
- [RUSTSEC-2026-0639](https://rustsec.org/advisories/RUSTSEC-2026-0639.html)
- [RUSTSEC-2026-0640](https://rustsec.org/advisories/RUSTSEC-2026-0640.html)
- [RUSTSEC-2026-0641](https://rustsec.org/advisories/RUSTSEC-2026-0641.html)
- [RUSTSEC-2026-0642](https://rustsec.org/advisories/RUSTSEC-2026-0642.html)
- [RUSTSEC-2026-0643](https://rustsec.org/advisories/RUSTSEC-2026-0643.html)
- [RUSTSEC-2026-0646](https://rustsec.org/advisories/RUSTSEC-2026-0646.html)
- [RUSTSEC-2026-0647](https://rustsec.org/advisories/RUSTSEC-2026-0647.html)
- [RUSTSEC-2026-0648](https://rustsec.org/advisories/RUSTSEC-2026-0648.html)

The [upstream 48.0.11 release, December 4](https://github.com/bytecodealliance/wasmtime/releases/tag/v48.0.11), and each of these RustSec entries identify 48.0.11 as patched on the 48.x line. This is a scoped correction, not a comprehensive runtime safety statement. Both exact pins and the runtime identity now move to 48.0.11; Cranelift moves to 0.135.11. All 32 affected registry records were checked against the [crates.io index](https://github.com/rust-lang/crates.io-index): prior checksums match, replacement versions exist and are not yanked, and dependency and feature metadata match after normalizing the coordinated patch version increments (excluding publication metadata/checksums). Preserve the other 181 of 213 package records and graph edges. The new lock is a mechanically prepared registry-verified patch, not an independently Cargo-resolved lock; exact-head Cargo --locked metadata, offline tests and advisory jobs must confirm it. The current CI's tracked/nonempty/unchanged lock checks remain byte-for-byte unchanged. No advisory exclusions, feature changes, probe weakening or candidate admission.

### Baseline transitive inventory and review

Read [resolution artifact 16033615740](https://github.com/MrPunyapal/TinyBuilder/actions/runs/47758955341/artifacts/16033615740) (Cargo.lock SHA-256 13fb82b0439b59f5ff405943961ceb381bbdcc20f4fdfa2196e6c7cf0dfa7894); parsed all 213 manifest package records and 213 resolved feature nodes, matching all lock name/version pairs, including the local MIT lab crate. All 212 other packages are registry sources; no missing license declaration. Counts by literal declared license expression: MIT OR Apache-2.0 99; Apache-2.0 WITH LLVM-exception 36; Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT 22; Unicode-3.0 18; Apache-2.0 OR MIT 11; MIT 11; MIT/Apache-2.0 4; Unlicense OR MIT 3; MIT OR Apache-2.0 OR LGPL-2.1-or-later 2 (r-efi 5.3.0 and 6.0.0, select permissive alternative after checking license text); one each: (Apache-2.0 OR MIT) AND BSD-3-Clause (encoding_rs), Apache-2.0 / MIT (fnv), Zlib (foldhash), BSD-2-Clause OR MIT OR Apache-2.0 (mach2), Apache-2.0 OR BSL-1.0 (ryu), (MIT OR Apache-2.0) AND Unicode-3.0 (unicode-ident), Apache-2.0 (witx). No mandatory copyleft identified in declared expressions. Preserve Apache/LLVM, BSD, Unicode and applicable MIT/Zlib notices; normalize historical slash syntax only after reading upstream license text. Metadata is not a full source/license-text or redistribution audit. 54 packages declare build-script targets and 15 proc-macro targets; build-time code is trusted supply chain, not guest code.

Feature review: Wasmtime's resolved features are anyhow, async, component-model, cranelift, once_cell, runtime, std, wasmtime-jit-icache-coherence, wat. WASI resolves p1 AND p2. Wasmtime-environ resolves anyhow, compile, component-model, gc, gc-copying, gc-drc, gc-null, stack-switching, std, threads; this does not imply runtime GC/threads admission. Cranelift-codegen resolves enable-serde, gimli, host-arch, incremental-cache, postcard, pulley, serde, serde_derive, sha2, std, timing, unwind. Pulley resolves decode, disas, encode, interp, std. Tokio net/rt/rt-multi-thread, Mio net, socket2 all, rustix fs/mm/net/process and Windows networking/IO/security/process-related bindings are present. These features are not guest grants, but they expand the native dependency surface. WASI p1 pulls p2/component-model/async despite default-features=false. The existing all-target metadata aggregates target-conditioned nodes; the Linux feature tree alone is not an exact per-platform build graph. Before license/feature signoff inspect new-head metadata and target-filtered graphs, actual license files/notices and link/build provenance, especially changed crates. Do not represent the baseline inventory as clearance of the new artifacts.

### Open source-review blockers (not fixed in this patch)

| Blocker | Existing evidence / required gate |
|---|---|
| Broad imports | worker.rs registers all synchronous WASIp1 imports, not an exact allowlist. Freeze per-profile allowed names/signatures and fail closed on extras; test actual binding surface. |
| Network/filesystem | NoPreopen/NoPath/NoSocket prove specific no-descriptor/no-preopen failures, not qualified DNS/TCP/UDP/loopback, file read/write, Windows aliases, junctions/symlinks or staging containment. Need positive controls and independent external canaries under approved outer isolation. |
| Native authority | Same-user worker may retain filesystem, network, process, inherited handle and other host privileges if compromised. Separate process/hash/env_clear are not a security boundary. |
| Cleanup | Direct-child kill/reap and scratch.close are not process-tree cleanup, cancellation or containment; require OS-enforced descendant lifetime and independently audited cleanup. |
| Synchronous operations | Hashing, canonicalization, tempdir/spawn, write_all, cleanup and potentially blocking native operations lie outside an independently enforced hard watchdog. Bound entire lifecycle and IPC, including compilation. |
| Deadline race | wait_until polls try_wait before checking deadline; a late exit may be accepted and kill/reap may race normal exit. Freeze ordering, record observed deadline and require reliable timeout/kill attribution rather than infer from readiness marker. |
| Reader termination | Detached stdout thread has no join/cancel proof; recv_timeout does not terminate a blocked reader (e.g. inherited pipe). Enforce bounded reader shutdown and classify missing proof as blocked. |
| Storage/residue | Tempdir is not a quota or residue audit. Need bounded bytes/inodes/metadata, independently verify no external writes and zero residue or explicit quarantine. |
| Memory/CPU | Guest StoreLimits/fuel/epoch are not hard whole-worker RSS/commit, total CPU or native resource limits. Measure and enforce OS-defined ceilings with separately qualified outer controls; no limits inferred from sampling. |

CandidateAdmission remains Denied and OuterIsolation Unqualified for every outcome. Source improvements and trusted controls may proceed remotely; actual outer isolation, process-tree/resource enforcement and hostile-code qualification need separate approved environments. No model/candidate execution, personal provisioning, private transfer, release, training or automatic merge. This patch deliberately does not change scope, shared guidance, existing Linux evaluator or 0.1 packaging. Existing skills already require the gates; maintainer should reconcile status after verified CI. New-head results remain unverified at authoring.
