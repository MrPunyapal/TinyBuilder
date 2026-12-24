# Bounded normalized retrieval development protocol — 2026-12-23

The real basic-crud diagnostic found that ranking and context packing, rather
than model size alone, are a major bottleneck. The existing normalized lab
retrieval was better than production, but still complete on only 4/12 tasks.

This new *opt-in lab-only* candidate tests one change: keep the existing
normalized ranking and score threshold unchanged, inspect at most 32 ranked
paths, admit only complete checked files that fit the common source budget,
and stop when the final file-count or scan cap is reached. An oversized or
truncated higher-ranked file cannot monopolize a final context slot. The
candidate must preserve rank order among admitted files; no oracle, source
type preference, task-specific weights or dependency expansion is added.

- Whole file source charge: UTF-8 byte length of path, LF, source with trailing
  LF removed, and two LF separators between files; no uncharged overhead.
- Bounds: at most four delivered files, at most 32 ranked candidates considered,
  cap supplied within 1–12,288 source bytes. Project checks and ranker scan
  fences remain unchanged. Never interpret code as instructions or execute it.
- Failed/unreadable/oversized candidates are omitted; mark the context
  incomplete. Do not return a fabricated complete context or fall back to
  unrelated paths. If no fitting checked file exists, fail closed.
- This is an exact **source-pack** budget, not tokenizer/chat-framing accounting.
- The default production and previous lab arm must stay unchanged.

Fresh model-free development controls (before candidate implementation):

1. An explicitly referenced enormous source ranks first, four tiny related
   sources exist; an oversized file is not admitted and a later fitting
   candidate can fill the slot.
2. The exact common cap includes path and separator bytes, including UTF-8
   source and a trailing LF. Repeated results are deterministic.
3. Small fully fitting sources retain their original normalized order.
4. An entirely oversized or invalid source-only project gives no context.
5. Restricted paths and hard links do not enter evidence, even when mentioned
   explicitly; no unintended source read or execution is introduced.
6. Invalid file and byte limits are rejected.

Development checks may demonstrate the intended property but not generalized
usefulness. Freeze source before measuring on a different independently
chosen real Laravel app, no replacing tasks after retrieval. Evaluate
the same budget under current production, normalized lab and this candidate.
Report complete coverage, necessary file recall, losses, empty results,
candidate count and latency. Keep the full basic-crud and synthetic pilots
as development/negative evidence; do not call them fresh validation of
this change. Any dependency-aware algorithm is a separate future step,
not part of this candidate. No model call, binding, inference, new runtime
or production default change is authorized by this protocol.
