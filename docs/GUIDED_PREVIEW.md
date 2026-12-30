# TinyBuilder guided Laravel developer preview

This unsigned, unnotarized command-line preview generates one owner-scoped
Laravel 13 CRUD resource. No subscription, Python, Rust, model or llama.cpp
installation is required. Use a terminal. Running without a subcommand
opens a different interface. Only `laravel-guide`, `laravel-plan` and
`laravel-preflight` are supported here. Other commands, including model
and natural-language modes, are unqualified. No server or weights ship.

## Verify and unpack

Choose the Windows x64 ZIP, Apple Silicon macOS tar.gz or Linux x64 tar.gz
(glibc 2.35 baseline) from the [guided preview release](https://github.com/MrPunyapal/TinyBuilder/releases).
The public release provides SHA256SUMS beside the archives. If delivered
in a CI wrapper, extract the wrapper first; its accompanying artifact.json
identifies the inner archive, source and target. Compare the selected
archive's SHA-256 with a separately trusted digest. A checksum from the
same download cannot authenticate its origin. Stop if verification fails
or the OS blocks execution.

From the download folder, replace the filename placeholder with the actual
archive name:

- Windows PowerShell: `Get-FileHash .\<archive>.zip -Algorithm SHA256`
- macOS: `shasum -a 256 ./<archive>.tar.gz`
- Linux: `sha256sum ./<archive>.tar.gz`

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

Enter one answer per line. Choose an unused migration timestamp in UTC,
after the migration that creates the users table.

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

Check the exit code immediately: `$LASTEXITCODE` in PowerShell or
`echo $?` in POSIX shells. Exit 1 blocks integration.
If the export itself is incomplete or changed, regenerate it in a new
directory with the same CLI version and repeat preflight.

If a destination already exists, stop. A fresh bundle name will not change
the app paths. Keep the original bundle and local edits. rc.2 cannot patch
an installed resource. To add a field, compare a fresh export with the
original bundle and your app, then merge the changes manually. Use a new
migration instead of rewriting an applied one. Keep the existing route
registration.

Exit 3 requires review. Check the listed files,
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

Use only one integration method. If only the route template blocks patch export,
keep your custom routes and confirm preflight without `--patch` returns 3
before manual integration. On exit 3 with a patch, verify its digest,
read the full diff and review Git filters and attributes. With Git installed,
run the check below. Apply only after it succeeds and you approve the diff.

```sh
git -C ../my-app -c core.autocrlf=false -c core.eol=lf apply --check --whitespace=error-all ../review.patch
git -C ../my-app -c core.autocrlf=false -c core.eol=lf apply --whitespace=error-all ../review.patch
```

Compare the result with the plan. In a disposable development checkout,
use your app's normal PHP/Laravel environment for these steps.

1. Confirm the database is disposable. Review and run only the generated
   migration in isolation.
2. Sign in and test owner isolation. For the example, visit
   `/tinybuilder/project-tasks/manage` and verify that a second user cannot
   view or change the first user's tasks.
3. After testing, roll back only that migration and verify the generated
   table is gone.
4. Revert the integration in the disposable checkout. Check that unrelated
   tables are intact and existing pages still work.

TinyBuilder never runs PHP or migrations for these commands.
To remove the preview delete only its extracted folder. Exported bundles,
applied changes and database migrations have independent lifecycles.

## Give preview feedback

Try this only in a disposable, authenticated Laravel 13 development app.
Use the [starter walkthrough](https://github.com/MrPunyapal/TinyBuilder/blob/main/docs/research/2026-12-25-laravel-starter-integration.md)
for owner isolation, CSRF, email verification where required, account-deletion
policy and rollback. Report the OS/architecture, shell, PHP and Laravel versions,
CLI version and checksum result, time to first export and working CRUD, any
manual edits and the first failed step with a sanitized error. Would you use
it again for the same task? Do not share credentials, private source or app
records. A successful export alone does not establish a safe integration.
