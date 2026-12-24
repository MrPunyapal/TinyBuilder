# Laravel source-reference retrieval — bounded lab protocol, 2026-12-23

## Motivation

Two public Laravel apps exposed missing dependencies and low complete-task
coverage. Normalized ranking and budget-aware admission help, but remain
insufficient. The next narrow candidate follows locally verifiable literal
PHP class references rather than asking a larger model to guess missing
source. Existing experiments and their outcomes are development evidence;
do not modify their tasks, tuning or results.

## Fixed candidate

- Scope: evidence retrieval for Laravel PHP projects. Opt-in lab only. The
  current product and all existing lab arms remain unchanged.
- Require an exact static Composer PSR-4 mapping of `App\\` to `app/`.
  If absent, invalid, or unreadable, fall back to unchanged budgeted normalized
  retrieval; do not guess a namespace mapping.
- Use the unchanged normalized query term extraction, ranking and score
  threshold. For ordinary application-code questions, prefer app, routes,
  database, bootstrap, config, lang and resources paths while preserving
  their relative rank. Do not use this preference for questions explicitly
  asking about tests, docs, Composer/package/dependencies, or README.
  Other eligible files remain fallback candidates, not globally banned.
- Inspect only the top two ranked application anchors, complete checked
  PHP files. A conservative lexical scan permits one unbraced namespace
  and literal top-level class import declarations before a class or
  route body. Support ordinary and grouped imports, simple aliases. Ignore
  comments and strings, reject unsupported PHP-mode exits, heredocs,
  malformed headers or duplicate aliases. Never execute PHP.
- An import must be directly mentioned as a case-preserving identifier
  in actual code outside its import line. For an `App\\` import, derive
  the relative `app/...php` path only from ASCII identifiers; re-read
  through Project checks and verify the declared namespace and class,
  interface, trait or enum match exactly. Reject ambiguity and absent or
  truncated targets. Never follow external, dynamic or guessed references.
- At most 16 local imports per anchor. For verified local imports, a fixed
  normalized-query relevance score of 10 per identifier/path hit and
  5 per target-source hit selects at most one relevant target per anchor;
  require at least one hit. Ties use path order. This is not semantic
  resolution. Merge anchor then selected edge then next anchor then remaining
  ranked files, de-duplicate, and use the already-reviewed 32-candidate
  whole-file budget admission. No recursion. No oracle, task-specific
  weights or output-dependent selection. No inferred route or calls to
  container resolution.
- Same cap (four files/8,192 source bytes in the intended comparison);
  all metadata and evidence report are categorical, no model or app code
  runs. An incomplete selection is never scored as complete.

## Development controls frozen before implementation

1. A policy's grouped literal App imports and referenced related model are
   found, while an unreferenced matching import, commented/quoted import,
   and dependency from a package outside App are ignored.
2. A namespaced controller uses a simple alias; the exact local declared
   target is validated, and a wrong declaration at the expected path
   cannot be promoted.
3. Runtime source preference excludes no source globally; explicit test
   request preserves the original normalized ordering.
4. Missing or different PSR-4 mapping falls back without graph expansion.
5. Hardlinks/reparse paths cannot become evidence. Invalid budgets and
   unsupported PHP forms fail closed or conservatively omit graph edges.
6. Exact source charging and existing budget constraints still hold.

Freeze the candidate before selecting a fresh external Laravel app and
authoring new questions/source-evidence oracle. Compare the same final
budget against flat lexical, production, normalized, budgeted normalized,
and reference-aware lab. Keep every task and report complete coverage,
required file hits/losses, empty contexts and budget overhead. Do not claim
a mechanism win from an aggregate if evidence loss or source incompleteness
is concealed. No production default change, model inference, model download,
runtime binding, merge or publication of any release.
