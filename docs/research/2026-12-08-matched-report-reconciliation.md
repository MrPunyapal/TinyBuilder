# Matched report reconciliation

2026-12-08. Read-only comparison of the preserved PR #30 report and the
corrected integration PR #35 report. This note records artifact evidence; it
does not rerun either evaluator or candidate.

## Source identity

| Source | Commit | Workflow run | Artifact | ZIP SHA-256 | Retention |
| --- | --- | ---: | ---: | --- | --- |
| Historical PR #30 | `027282dd83c5dc80949b529d0dcdcda90892c49f` | [47761731034](https://github.com/MrPunyapal/TinyBuilder/actions/runs/47761731034) | `16034176895` | `ee8b0ca8aa1690dd4824cc8b9e158f31694b2adb67a9c0ce368b418f608d5027` | created Dec 7; expires Dec 21, 2026 |
| Corrected integration PR #35 | `ea573322268f365b9c56a9b6885ba82ffe1bb118` | [48003065837](https://github.com/MrPunyapal/TinyBuilder/actions/runs/48003065837) | `16142322312` | `3d5c9be65d34c536b4439aa0eed00acec46255884a51d965e1a7d154539a1890` | created Dec 8; expires Dec 22, 2026 |

Both workflow artifacts contained `matched-report.json`, exactly 245,001 bytes.
Their uncompressed member SHA-256 was
`864d6bc638f3348aff3b682dece8ac6e720e39c9f09edaa3b98b8fc20481bf0c` for both.
The complete member byte strings compared equal. Exact ZIP bytes for all four
retained evidence artifacts (#30, #31, corrected #32, #35) are preserved under
[`evidence/archives/`](evidence/archives/). The report copy is
[`evidence/matched-report.json`](evidence/matched-report.json); separate
artifact identities and provenance are recorded in
[`evidence/matched-report-provenance.json`](evidence/matched-report-provenance.json).

## Comparison result

The identical report has 330 ordered trial rows: 300 reference trials (60 per
arm) and 30 negative controls. It has the same manifest digest
`8cc7b2da0a892acd9ec67cbd2d9ecb528e2618bc2223be016241d8617b5cf192`, the same
five arms and all the same fields. Byte equality covers every trial key and
ordering, request digest, readiness result, attempted/staged edit count,
reference-match value, abstention, malformed response, stale-evidence and
budget outcome. The report records 50/60 proposal-ready panels in each arm;
full reference matches are 40/60 for single-edit and 46/60 for each other arm.
The independent round-limit control records four callbacks and denial of the
fifth.

`semantic_correctness` is explicitly null and `semantic_observations` is zero.
These are deterministic scripted controls, not model outcomes, semantic PHP
results, or evidence of runtime/tokenizer performance. The corrected scorer's
successful workflow is corroborated by exact report identity, not used as a
substitute for comparing report contents.

## Method and limits

The two artifacts were fetched through the connected GitHub artifact reader.
ZIP identity and the uncompressed report member digest were calculated in
memory; the report itself was then archived unchanged. No source code, scorer,
manifest or historical runner was executed. GitHub reported both artifact
digests, creation times and expiration times shown above. The provenance
ledger keeps historical and corrected source identities distinct even though
their report member bytes are identical.
