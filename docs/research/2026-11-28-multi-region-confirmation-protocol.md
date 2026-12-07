# Multi-region retrieval confirmation protocol

Freeze the candidate at 44037156dd1ae20803e6627a01c5decf83f217c7.
Do not change its Rust implementation for this evaluation. The new fixtures
contain 24 prompts across six authored synthetic repository lineages, with
12 distant-region prompts, including six repeated-identifier cases, and
12 single-region or short-file controls. Three prompts also require a second
file. These sources are inert and may contain incomplete code.
Only source files are materialized in probe roots.

Reuse the existing exact byte and coordinate checks, limits, source
integrity checks, original comparator, identifier-aligned comparator and
one-region diagnostic. Run three full sweeps with process-start order
offsets 0, 1 and 2. For each case and arm, take nine timed calls across three
starts. Report medians of case medians and nearest-rank p95 for each sweep.
Record both original and aligned latency comparisons. Keep the existing
20% threshold versus the original normalized selector. Require it in every
sweep for a repeatable pass. These sweeps assess repeatability on one host.

The candidate must also deliver at least 90% complete tasks and 90% of all
required spans, improve distant-task coverage over both existing arms,
preserve baseline documentation and control spans, and pass all scope,
budget, completeness and stability checks. Evaluate the frozen fixtures once
and preserve every sweep regardless of outcome. Repeated-identifier coverage
is a reported diagnostic. No model, generated code or product change is
needed.
