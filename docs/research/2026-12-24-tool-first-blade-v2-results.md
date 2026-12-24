# Blade v2 hosted Laravel fixture results — 2026-12-24

The [trusted Laravel job](https://github.com/MrPunyapal/TinyBuilder/actions/runs/51585064925/job/159436330321)
passed all 15 acceptance tests with 318 assertions, no failures and no
skips. The two form recovery tests covered failed creates and edits,
including isolation of the affected row.

| Identity | Value |
| --- | --- |
| Qualified commit | [`24dd45ec408280cf66a5a43f1ff3dd9b285c3d26`](https://github.com/MrPunyapal/TinyBuilder/commit/24dd45ec408280cf66a5a43f1ff3dd9b285c3d26) |
| Git tree | `1e2daaccd19d442926aedf04823e6ca2e664fe32` |
| [Blade v2 oracle](evidence/tool-first-laravel-blade-v2/expected-bundles.json) SHA-256 | `318f69dbcf0631e64a14f008475cdab06a71c6cbf445ff9ffadedd02d758d438` |

| Acceptance suite | Tests | Assertions |
| --- | ---: | ---: |
| Backend CRUD | 6 | 122 |
| Blade management | 3 | 71 |
| Blade form isolation | 2 | 38 |
| ChoreItem human-authored intent fixture | 4 | 87 |
| **Total** | **15** | **318** |

Three separate diagnostics passed with seven assertions. PHPUnit reported
a deprecation. All ten workflows for this commit passed after the
deterministic macOS retry (job `159453888080`) ran its test step.

## Scope

The [protocol](tool-first-blade-v2.md) used trusted deterministic bundles
in a disposable Laravel 13 application with SQLite. ChoreItem used the
human-authored expected specification. No inference was replayed. The v1
observations and [6/8 natural-language result](2026-12-23-tool-first-laravel-reliability.md)
remain unchanged, including 0/2 correct explicit refusals.

This evidence covers the tested CRUD fixtures only. General application
generation, browser CSRF enforcement, fresh installation, sandboxing and
release readiness remain outside its scope.
