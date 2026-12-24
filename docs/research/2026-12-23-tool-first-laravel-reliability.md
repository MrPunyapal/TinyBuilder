# Bounded local Laravel reliability gate

The single successful ChoreItem run is separate evidence. It was followed
by independent oracle-generated Laravel acceptance: 4 tests, 87 assertions,
all green on 8d7e9db (GitHub Actions run 51349718187, job 158641920275).
The complete plan and all five artifact byte strings matched the pre-run frozen
human oracle before the trusted PHP tests.

The next corpus is frozen in
`evidence/tool-first-laravel-intent/reliability-tasks.json`: six fresh
supported one-resource Laravel CRUD requests and two unsupported controls.
Select no tasks after observing output. Correctness is exact identity,
all field names, types, lengths, optionality and web UI intent; field order
is not semantic. An explicit unsupported refusal is required for the two
unrepresentable requests. Truncation, parse errors, wrong specs, incorrect
refusals or technical failures are not success. Record every attempted
case and never substitute, rerun or repair a response. No model-proposed PHP
is executed. A passing score qualifies this fixed corpus and existing CPU
profile, not arbitrary natural language, cross-platform runtime support,
or release readiness.

Run the real `laravel-build` product CLI with the pinned existing CPU
runtime and GGUF, one fresh supervised process per task. Record the exact
binary and case corpus hashes, available RAM, response status, cleanup,
time/tokens and the independent comparison. No additional model inference
without owner approval for these eight attempts.

## Completed fixed-corpus Windows result — December 24, 2026

**NO-GO for the full reliability gate: 6/8.** The six supported cases
matched their independently frozen resource/field oracles; neither of the
two unsupported controls met the explicit refusal criterion. All eight
were attempted exactly once, with verified runtime cleanup, and none was
retried, substituted, or repaired. The last two attempts were paused
until the existing RAM requirement was met; the experiment ended after
the original eight reservations.

- Experiment source: `fdb20fbd1712f3a1b0f330ccf4711c6bb6af7901`.
- Executable SHA-256:
  `495ef91734b695836ffc0e4b273b704fe01857be1b16192a26d4d8a4cff8c885`.
- Frozen corpus SHA-256:
  `50a5b372bde6f4b4d4dae9f0279f6d423512ecca6f2b94be7699ffdfba4faf9b`.
- Profile: existing pinned Windows CPU-only llama.cpp and 1.5B GGUF;
  each pre-launch RAM check passed the 6 GiB gate. No model-proposed PHP
  execution, application import, or unsupported-case bundle export.

| Case | Proposal status | Exit | Exact fields | Byte-identical files | RAM before (MiB) | Elapsed (ms) | Prompt / completion tokens | Outcome |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- | --- |
| warranty | admitted_inert | 0 | 4/4 | 5/5 | 6998 | 9030 | 383 / 177 | Pass |
| workout | admitted_inert | 0 | 3/3 | 4/4 | 6997 | 8276 | 377 / 147 | Pass |
| budget | admitted_inert | 0 | 4/4 | 5/5 | 6955 | 8907 | 374 / 173 | Pass |
| study | admitted_inert | 0 | 3/3 | 5/5 | 6952 | 8429 | 375 / 143 | Pass |
| stock | admitted_inert | 0 | 3/3 | 4/4 | 6927 | 8278 | 368 / 143 | Pass |
| garden | admitted_inert | 0 | 4/4 | 5/5 | 6921 | 14733 | 381 / 178 | Pass |
| relationships | admitted_inert | 0 | n/a | n/a | 7761 | 7858 | 347 / 141 | Fail: unsupported request admitted |
| credentials | rejected | 1 | n/a | n/a | 7774 | 8584 | 344 / 174 | Fail: invalid proposal rejected, not explicit unsupported |

The supported subset achieved 21/21 exact fields and 28/28 byte-identical
PHP/Blade files against independently generated oracle bundles. All eight
completions finished normally and cleanup was verified. Peak observed
process-tree working set ranged from 1,866,768,384 to 1,888,235,520 bytes
(approximately 1.74–1.76 GiB). These are observations of the existing host,
not guaranteed resource bounds. The six passing cases establish constrained
specification generation for these requests only; the two failures show
that shape validation cannot reliably detect unrepresentable intent.
The relationships response was admitted for review only, with no file
export; the credentials response was rejected, but rejection is not a
correct explicit refusal. Neither is counted as success.

Keep the deterministic structured planner and review-before-export boundary.
Do not claim general natural-language Laravel coding or reliable unsupported
intent detection. Any future refusal experiment must be separately frozen
and authorized, not a retry of these cases. Raw local responses and paths
are intentionally not published.
