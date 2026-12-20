# December 20 native tooling migration

Draft [PR #53](https://github.com/MrPunyapal/TinyBuilder/pull/53) targets the
read-only product. The pre-migration tree is
[8814ec53d6cc6bdb2bf6b6b0116c17e086c953da](https://github.com/MrPunyapal/TinyBuilder/tree/8814ec53d6cc6bdb2bf6b6b0116c17e086c953da).
Inspect prior revisions as Git data only. Commit 6891897 moved 220 files
with unchanged contents, including all 203 Python files. A subsequent Git
tree comparison against 10affa1 caught seven lost executable bits on archived
Linux and macOS packaging scripts. Their original modes were restored.
The archived layout is
for inspection. Historical reports, their failed trials, source pins, model
oracles and evidence ZIPs remain in their original revisions. No historical
or generated application ran during this migration.

## Supported roles and limits

| Role | Current owner | Boundary |
| --- | --- | --- |
| CLI, guided sessions and TUI | rust/src/main.rs, application.rs, tui | Native read-only operations, explicit model selection |
| Project context, reads and search | project.rs, context.rs | Existing file, link, secret and budget rules |
| Agent and protocol | agent.rs, grounded.rs | Native calls and explicit strict JSON, no prose execution |
| Runtime identity, process and loopback | runtime.rs, process.rs, loopback.rs | Existing trusted files only, no downloader or installer in the product |
| Package and input checks | tooling, crate_notices, package_inventory, native_package_smoke | Unsigned staging only, independent static review and clean-host checks remain separate |
| Deterministic benchmark | file_bench and matched_proposal_eval with tooling | Synthetic file fixture and exact 330 scripted rows, no semantic observations |
| Control tests | tooling/tests/trusted.rs | Fixed, hosted-only Laravel and PHP reference cases, no candidate input |
| Research, mutation, external tools and storage | archive/python and lab-only examples | No native permission expansion. No prototype command runner, approvals, managed installation, SQLite migration, live MCP or delegated service |

The [role inventory](../PYTHON_ROADMAP.md) records further differences.
Archived experiments, wheel packaging and PyInstaller launchers are outside
the native build. No parity claim applies to them. In particular, no new
persistent memory store was introduced. Keep research and Soup separate.

## What changed and how to check it

The [tooling guide](../../tooling/README.md) contains exact commands and the
build-only dependency review. A clean native source subset builds and tests
without the archive. Cargo uses separate Rust 1.88 lockfiles for product
and tooling. The advisory job includes the patched Crossterm inventory and
both locks. Only manual runtime jobs fetch pinned archives. The older b6500
input can be inspected but cannot be staged by the package driver. Live
Laravel controls also require manual dispatch. PR checks compile their drivers
and verify frozen fixture identities, without claiming framework passes.

The corpus export retains source-only panels, reference repairs and wrong
replacements. The manifest digest is
`8cc7b2da0a892acd9ec67cbd2d9ecb528e2618bc2223be016241d8617b5cf192`.
The current Rust evaluator reproduced both original reports on Windows.
The session SHA-256 was
`35aad1ed775643a8505a223cbf712bf94fcb1c4299fa15e0e45287232ae23185`.
The transport SHA-256 was
`c2e23c30b021a25cf426f0a73f83112f612a2a5d00258cd5ebbc93206d3bab4a`.
The historical lane verified five source snapshots and all four retained
artifacts from anchor 3970bd4a7241730b22fe4ae983b7c2a4028f73be.

At f3ba89f0e82103bb86fd5db539d6757090174db7 on Windows x64 with Rust
1.96.1, the offline `controls run native-one` and `controls validate native-one`
commands passed. The report SHA-256 was
`bc6a07d62e32d56a54cef3de52b26b02eb6dfef558a70243ad56613965e09148`.
There were 195 native passes and one ignored manual timer, 29 focused
passes overlapping the native suite, 16 tooling passes with two hosted
tests ignored, and six guidance passes. The new native-regression-v1 format
does not certify historical schema 5 or 6 runs. Preserve their original
logs and validation rules. The static verifier also rejected wrong commits,
archive digests and independent build inventory digests in synthetic tests.

## Open gates

Check current head CI independently. Earlier green jobs do not transfer.
The synthetic first launch and archive tests give no real loader, installation,
signing, runtime, resource or model results. No real archive or model was
obtained. Independent review is still needed for the manual build, static
verifier and hosted controls. The live packaged ten-trial launcher and
Windows listener and forced-cleanup campaign remain archived pending
a separately reviewed native equivalent. Keep the original genuine-read
10/10 requirement, all failures and all unattempted trials. Do not treat
the classifier tests or a lab binary as a packaged pass.
