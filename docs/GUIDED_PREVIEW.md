# TinyBuilder guided Laravel developer preview

This unsigned, unnotarized command-line preview generates one owner-scoped
Laravel 13 CRUD resource. No subscription, Python, Rust, model or llama.cpp
installation is required. Use a terminal. Running without a subcommand
opens a different interface. Only `laravel-guide`, `laravel-plan` and
`laravel-preflight` are supported here. Other commands, including model
and natural-language modes, are unqualified. No server or weights ship.

## Verify and unpack

Choose the Windows x64 ZIP, Apple Silicon macOS tar.gz or Linux x64 tar.gz
(glibc 2.35 baseline). If delivered in a CI wrapper, extract the wrapper
first. Compare the inner archive's SHA-256 with a separately trusted digest
using `Get-FileHash` (PowerShell), `shasum -a 256` (macOS) or `sha256sum`
(Linux). The accompanying artifact.json identifies the archive, source and
target. A checksum from the same download cannot authenticate its origin.
Stop if verification fails or the OS blocks execution.

Extract into a new directory outside the app. Check build.json for the
source commit, platform, product version and file hashes. Open a terminal
in the extracted folder containing the executable. The examples assume an
existing trusted sibling app named my-app. On Windows PowerShell replace
`./tinybuilder` with `.\tinybuilder.exe`.

## Generate and review

```sh
./tinybuilder --version
./tinybuilder laravel-guide --emit ../new-bundle
```

Enter one answer per line. Choose an unused migration timestamp in UTC.

```text
crud
ProjectTask
tb_project_tasks
project-tasks
2026_12_23_180003
yes
title string required 48
completed boolean required
done
```

Review the fields, destinations and routes. Type `edit` to change fields,
`:cancel` to stop or `export` to write a new bundle. No relationships,
credentials or custom logic. Never enter secrets. Omit `--emit` to preview
a specification. For an existing specification use
`./tinybuilder laravel-plan --spec ../spec.json` with UTF-8 JSON without a BOM.
If export fails, inspect any partial directory and retry with a fresh name.

```sh
./tinybuilder laravel-preflight --bundle ../new-bundle --project ../my-app
```

Exit 1 blocks integration. Resolve conflicts or regenerate a changed
bundle with this version. Exit 3 requires review. Check the listed files,
classes, routes, table, migration order, database prefix and identifier
limits. Confirm standard bigint users, web authentication and CSRF. Use
stable local directories without concurrent writers. Preflight cannot
detect every dynamic route or verify installed Laravel dependencies.

## Integrate manually in a clean development checkout

Review tinybuilder-plan.json and each listed file. Copy only those files
to unused destinations, creating missing namespace directories. Insert
the registration once in active PHP in routes/web.php before any closing
tag and outside unintended route groups. Alternatively, for the exact LF
starter welcome route or a bare `<?php` line with LF, request a new patch.

```sh
./tinybuilder laravel-preflight --bundle ../new-bundle --project ../my-app --patch ../review.patch
```

Use only one integration method. If patch export refuses custom routes,
keep them and use manual integration. On exit 3 verify the patch digest,
read the full diff and review Git filters and attributes. With Git installed,
run the check below. Apply only after it succeeds and you approve the diff.

```sh
git -C ../my-app -c core.autocrlf=false -c core.eol=lf apply --check --whitespace=error-all ../review.patch
git -C ../my-app -c core.autocrlf=false -c core.eol=lf apply --whitespace=error-all ../review.patch
```

Compare the result with the plan. Use your app's normal PHP/Laravel
development environment to review and run the migration against a disposable
database, test owner isolation and verify rollback. For the example, sign
in and visit `/tinybuilder/project-tasks/manage`. TinyBuilder never runs
PHP or migrations for these commands. To remove the preview delete only
its extracted folder. Exported bundles, applied changes and database
migrations have independent lifecycles.
