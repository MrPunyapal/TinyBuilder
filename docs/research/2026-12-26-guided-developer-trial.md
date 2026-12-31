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
  its bundled guide and a pinned copy of the [starter checklist](2026-12-25-laravel-starter-integration.md).
  Record the exact documentation revision. Keep onboarding and manual
  integration time in the result.

Prepare identical disposable copies of the [Livewire starter](https://github.com/laravel/livewire-starter-kit/tree/4f798b4d1826595ca89f6a882505a0fed0093beb)
with matching lockfile hashes, PHP/Laravel versions, original custom
routes, SQLite foreign keys and synthetic accounts. Use a common OS and
shell. Begin with the fixture versions in the starter checklist (PHP
8.5.14, Laravel 13.49.0, Livewire 4.4.13); freeze the actual provisioned
versions and lockfile hashes for both groups. Stage the archive and
trusted digest offline. Stop on integrity or OS trust failures. Follow
existing isolation requirements for executing generated PHP. Keep
evaluator checks and reference solutions private.

A facilitator prepares four independent, disposable checkouts and verifies
the original dashboard/settings, browser login, database isolation, and
existing tests before participants start. Do not change requirements,
versions or test criteria after assignment. Record the archive source
commit, target, product version and digest, plus the pinned docs revision.
Use rc.2 only, not newer source-build behavior, for the guided group.
Before scoring, require the unmodified app to fail the task, a reviewed
solution to pass, and a deliberately unscoped implementation to fail.
The facilitator runs these controls before the trial, not during timed
attempts. No participant recruitment or pilot fixture execution has
occurred.

## Give both groups this task

Build a personal packing list for verified users with JSON CRUD and a
Blade management page. Each item needs a label of 1–48 characters and a
required packed flag. Keep the existing dashboard and settings. Prevent
account deletion while items remain and explain why without signing out.
Supply a reversible migration. Choose your own file layout.

## Score behavior

Start the clock at task handoff with the app and ordinary Laravel tools
ready. Guided archive verification, unpacking, guide reading, export,
manual review, integration, debugging and testing all count. Baseline
users receive the same task and acceptance requirements with ordinary
Artisan documentation. Record first usable scaffold, first working page,
submission and the first point requiring help. Stop at 90 minutes; do not
extend a failed attempt. Reserve up to 15 minutes after submission for the
facilitator's fixed checks, and a separate 10-minute guided preflight
comprehension check. Require every behavior below to pass for an
independent completion; check the frozen submission, not a repaired copy.
If the fixed evaluation cannot finish in its own timebox, mark the
missing checks not-run and that attempt inconclusive.

1. Create, read, update and delete work. Invalid input leaves data intact.
   A second owner cannot list, read, edit or delete another owner's items
   or assign ownership through submitted input.
2. Guests and unverified users are denied on both interfaces. A normal web
   form succeeds. With the same session, a POST lacking both trusted origin
   evidence and a CSRF token fails without a write.
3. Verify the [account lifecycle and rollback checks](2026-12-25-laravel-starter-integration.md)
   against the agreed policy, including a successful empty-account deletion,
   safe refusal when owned records remain, and no unexpected logout or
   data loss. Existing starter tests still pass. Test the working resource
   before rollback; roll back only its isolated migration, revert the
   integration, then confirm the original app and unrelated tables remain
   intact. Record separate outcomes for each numbered requirement.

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
