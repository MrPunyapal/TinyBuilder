# Scoring filter and mask reuse confirmation protocol

The uninstrumented Windows scoring-only binary has SHA-256
`72141e7b4f1e7752841ad1c25188c1110219fdaa563b7cc3b275bb92ad2d0bfb`.
The combined candidate is
`b44095d9ccfc52c5d63cf615179e3a01bf5714da27b6e42e354125c3c1bac342`.
The difference is using the already-computed aligned masks in the PHP
window fallback. Owner ranking is disabled in both arms.

The development replay is the existing 20 tasks followed by two Brick
Math repeats. It required identical payloads, 18/20 complete tasks and
spans, and Brick Math overhead of at most 20% in each sweep. It passed.
Freeze the fresh scorer, task annotations and builds before measuring
the fresh corpus. The public source lineages are Doctrine Collections
2.3.0, League CommonMark 2.7.0, php-amqplib v3.7.2 and Nette Utils
v4.0.7. Exact commits, manifest license metadata and tree digests are
in the [scorer manifest](../../benchmarks/php_mask_confirmation_cases.py).
They are separate repositories from those used to diagnose the change.
The chosen tasks use one short, one medium and one long method, a
manifest lookup and a documentation lookup per project. Source remains
external and inert. Gold annotations stay outside the retrieval roots.

Run three full rotated sweeps over all 20 tasks. Use nine samples in
three launches per task and arm. Require 18/20 complete tasks and spans,
including verified exact direct owners for qualified tasks. Require
identical filter and mask payloads, zero wrong owners and reported
evidence violations, stable payloads and unchanged pinned inventories.
Preserve all ordinary spans from normalized retrieval. Require no
more than 20% aggregate or per-project median latency overhead in any
sweep. Keep every failure in the denominators.

Rebuild the filtered binary as in [Brick Math scoring](2026-12-01-brick-scoring.md),
then switch `RegionSource::Reuse, windows` to
`RegionSource::ShareMasks, windows` in the scratch
`retrieve_lab_php_windows` and build again as `brick-masks.exe`.
Acquire the manifest pins using `php_upstream_corpus.acquire_all`.
Use the archived diagnostic runner in the working branch.

```powershell
$env:PYTHONPATH = (Get-Location).Path
python benchmarks/diagnostics/php-syntax-20261201/brick_filter.py E:/scratch-binaries E:/php-lexer-trees --compare-masks
python benchmarks/diagnostics/php-syntax-20261201/brick_filter.py E:/scratch-binaries E:/php-mask-trees --fresh-mask
```
