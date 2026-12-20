---
name: tinybuilder-release
description: Qualify native TinyBuilder read-only release candidates on Windows, macOS and Linux without broadening supported capabilities.
---
# Release

Read docs/RELEASE_0_1.md and docs/CLEAN_MACHINE_ACCEPTANCE.md at current head.
Verify exact artifact, source, runtime/model hashes, notices, dependency and
trust/signing status, CI, security review and actual clean-machine lifecycle.
Keep native read-only scope, unchanged genuine-read 10/10 oracle and separate
Python/lab examples. Do not conflate development-host, CI or WSL evidence
with independent clean-machine qualification. Record standard-user/offline
checks, platform, cleanup and failures. Do not publish, tag, merge or download
weights without approval. Use knowledge-maintenance to record evidence.

Use the [native tooling guide](../../../tooling/README.md) for synthetic
packages, static checks and model-free regression reports. Keep manual
runtime jobs separate. Require independent digests for static acceptance.
The current regression format cannot validate a historical report.

Historical December 14 instructions apply only at their original commits.
See the [ledger](../../../docs/research/2026-12-14-runtime-contract.md)
for the reviewed diff scope, full checks and limitations. On the stacked
[Phase 2 branch](../../../docs/research/2026-12-14-runtime-phase2.md) use
the same command with --full and retain --full when adding --validate.
For [eligibility](../../../docs/research/2026-12-14-runtime-eligibility.md) keep all suite logs beside the schema 4 report. Validate older reports at their original commits.
For [December 15 corrections](../../../docs/research/2026-12-15-review-corrections.md)
use schema 5 and retain the same suite selector and all logs for validation.
Distinguish the b12658 example from the supported b12359 pin.
Use only the unarmed --fixture rehearsal for Windows smoke checks. Passes include
reproduced defects. They never authorize a launch or satisfy the read gate.
