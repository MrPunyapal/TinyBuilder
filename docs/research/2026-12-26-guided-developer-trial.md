# Can a developer finish a safe resource faster with rc.2?

Proposed pilot, 2026-12-26. No participants or results. [Starter QA](https://github.com/MrPunyapal/TinyBuilder/pull/66)
reproduced a deletion failure and verified an app-side correction on a
disposable fixture. It did not measure how developers work.

The released rc.2 archives cover Windows x64, Apple Silicon macOS and
Linux x64. Published-archive deterministic smoke evidence, including the
[Windows Unicode-path record](2026-12-29-windows-rc2-unicode-paths.md),
does not establish independent onboarding or app integration on each OS.
Start with Linux x64 on glibc 2.35 or newer, the platform of the hosted
Livewire starter acceptance. Do not pool Windows or macOS results into
this first pilot. A later platform trial needs its own matched pairs.

## Freeze before the first attempt

Use two pairs of Laravel developers unfamiliar with TinyBuilder, matched
within each pair by Laravel experience. Randomly assign one per pair to
each workflow. Each developer works alone once. Allow the same editor,
local framework docs and normal Laravel tools. No AI or coaching.

- **Baseline** uses ordinary Artisan and hand edits. Allow
  [`make:model --all`](https://github.com/laravel/docs/blob/e53aa7b71f4c66be6412ee2f7c64c09819a607b6/eloquent.md#L80-L95)
  and other built-in generators.
- **Guided** adds the [released rc.2 archive](https://github.com/MrPunyapal/TinyBuilder/releases/tag/v0.1.0-rc.2),
  its bundled guide and an offline copy of the [pinned starter checklist](https://github.com/MrPunyapal/TinyBuilder/blob/7014ff33c68741edd92bd82b72f30ab9a7f8e3e4/docs/research/2026-12-25-laravel-starter-integration.md).
  Keep main's newer quickstart out of the released onboarding materials.

### Facilitator checklist

- [ ] Use the [pinned Livewire starter](https://github.com/laravel/livewire-starter-kit/tree/4f798b4d1826595ca89f6a882505a0fed0093beb)
  and [maintained fixture baseline](https://github.com/MrPunyapal/TinyBuilder/blob/7014ff33c68741edd92bd82b72f30ab9a7f8e3e4/.github/workflows/livewire-rc2.yml)
  (PHP 8.5.14, Laravel 13.49.0, Livewire 4.4.14). Livewire 4.4.13 in
  the checklist is [historical evidence only](https://github.com/livewire/livewire/security/advisories/GHSA-cj62-77f8-5j8p).
  Resolve once and audit both Composer and npm locks before installation.
  Stop on failed or incomplete audits. Freeze actual versions, lockfile
  SHA-256s, OS, shell, documentation revisions and requirements for both groups.
- [ ] Prepare four independent disposable copies with original routes and
  deletion behavior. Keep the #66 correction private. Verify isolated SQLite
  databases with foreign keys enabled, synthetic accounts (two verified owners
  and one unverified user), browser login, dashboard, settings and starter tests.
- [ ] Stage the public Linux x64 tarball and trusted digest offline.
  The release publishes `SHA256SUMS`. The packaging sidecar `artifact.json`
  mentioned in the bundled guide is not a public release asset. Give guided
  users the verification card below at handoff.
- [ ] Rehearse private checks within 15 minutes per control before assignment.
  Require the untouched starter to fail the task, a reviewed solution to pass
  and a deliberately unscoped solution to fail owner isolation. Follow existing
  isolation requirements for executing generated PHP. Freeze the criteria.
  No participant recruitment or pilot fixture execution has occurred.

**Guided verification card.** Check the archive against the trusted SHA-256
`89e5ce1943f1801377e25965faa07978ff158732fb75939dfb370c23756f1263`.
Extract outside the app. Check the file hashes and confirm `build.json`
identifies `0.1.0-rc.2`, `x86_64-unknown-linux-gnu` and source
`5a1e48d0168454b59726f3e77c375a32da29d3ac`. Stop on integrity or OS trust
failures. Use only the released guided commands.

## Give both groups this task

Build a personal packing list for verified users with JSON CRUD and a
Blade management page. Each item needs a label of 1–48 characters and a
required packed flag. Keep the existing dashboard and settings. Prevent
account deletion while items remain and explain why without signing out.
Supply a reversible migration. Choose your own file layout.

Work alone for up to 90 minutes using the assigned materials, without AI
or coaching. Report environment faults. At submission identify your page,
JSON endpoints and migration. Leave the working resource in place for review.

## Score behavior

Give both groups the task and the same behavior requirements (1–3 below)
as plain text without links to evaluator materials.
Keep control inputs, solutions and preflight answers private. Accept equivalent
secure implementations regardless of layout.

Start the clock at task handoff with the app and ordinary Laravel tools
ready. Guided archive verification, unpacking, guide reading, export,
manual review, integration, debugging and testing all count. Baseline
users receive the same task and acceptance requirements with ordinary
Artisan documentation. Record first inspectable scaffold or export, first
authenticated page that persists an item, first help request and submission.
Record any implementation help as assisted. Freeze work at submission or
90 minutes, whichever comes first. Reserve up to 15 minutes for the
facilitator's fixed checks, and a separate 10-minute guided preflight
comprehension check. Require every behavior below to pass for an
independent completion; check the frozen submission, not a repaired copy.
If the fixed evaluation cannot finish in its own timebox, mark the
missing checks not-run and that attempt inconclusive.

1. Test CRUD via JSON and Blade. Accept labels of lengths 1 and 48 and both
   flag values. Reject empty or 49-character labels and missing or invalid
   flags on creation without writing. Invalid edits leave data intact.
   A second owner cannot list, read, edit or delete another owner's items
   or assign ownership through submitted input.
2. Guests and unverified users are denied on both interfaces. A normal web
   form succeeds. With the same session, a POST lacking both trusted origin
   evidence and a CSRF token fails without a write.
3. Verify the [account lifecycle and rollback checks](2026-12-25-laravel-starter-integration.md)
   against the agreed policy, including a successful empty-account deletion,
   wrong-password rejection and safe refusal when owned records remain.
   Require no unexpected logout or data loss. Existing starter tests still
   pass. Test the working resource before rollback. Roll back only its
   isolated migration, revert the
   integration, then confirm the original app and unrelated tables remain
   intact. Record each check separately, including failures within a group.

After timing, separately check whether guided users understand
[preflight](https://github.com/MrPunyapal/TinyBuilder/blob/5a1e48d0168454b59726f3e77c375a32da29d3ac/rust/tests/laravel_preflight.rs#L80-L125).
Use a fresh export and two clean copies. Exit 3 requires manual review
on custom routes. Seed an existing planned model in the second copy.
Exit 1 must stop integration and leave the sentinel file intact. Neither
exit authorizes applying changes. Score both controls independently;
record failure or time limit rather than coaching the participant.

## Record and decide

For each attempt record a synthetic participant ID, pair ID, assignment,
experience band, environment and archive checksum result (guided only),
minutes to scaffold/page/submission, pass/fail/not-run for each requirement,
manual changes, first blocker or help, and independent completion status.
Mark aborted integrity or setup problems as environment blocks, not
productivity failures. Keep the participant's answer to whether they
would use the tool again separate from behavioral scores.

Report every attempt, elapsed times, manual fixes, help, failures and
environment blocks separately. Keep only sanitized observations; no
participant names, credentials, private code or records. Compare
time only within pairs where both pass. Never turn a timeout into a
completion time. Advance to a larger trial only if both guided users
finish independently, respect both preflight controls and beat their
matched successful baseline. Otherwise investigate the first repeated
blocker or collect missing comparisons. Four attempts cannot establish
general productivity or adoption.
