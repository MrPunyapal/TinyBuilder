# Bounded multi-region development protocol

Freeze the four authored repository fixtures and gold annotations before
running any arm. The 12 cases require 17 spans. The distant group includes
implementation, documentation, mixed and repeated-identifier cases.
Each repository also has a single-region and a short-file control.

Compare the original normalized selector, identifier alignment and the
new multi-region selector. Check exact original source bytes, canonical
paths, line and byte ranges, region order, completeness and UTF-8.
Keep the evaluator outside the source roots. Allow at most three regions
per file and four files per task. Keep the 12,288 source-byte ceiling per
file. Charge the candidate's additional range labels and gap markers to
that same ceiling. The outer serialization is benchmark transport, with
no model prompt or tokenizer involved.

Use three rotated process starts per case and arm, three timed calls per
start, and median and nearest-rank p95 of case medians. Gate at 16/17
spans, a strict improvement in distant complete tasks over both existing
arms, no lost baseline documentation or control spans, no scope or
completeness violation, and at most 20% median overhead versus original
normalized. Keep every result and stop after this development checkpoint.
