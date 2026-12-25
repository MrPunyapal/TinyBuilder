# Integrating one resource into an authenticated Laravel 13 starter

Source review, 2026-12-25. The walkthrough below has **not been run**.
The [Laravel fixture results](2026-12-24-tool-first-blade-v2-results.md)
cover specific generated bundles. They do not establish browser CSRF
enforcement or compatibility with this starter.

## What to check before copying files

- **Routes.** The [Livewire starter](https://github.com/laravel/livewire-starter-kit/blob/4f798b4d1826595ca89f6a882505a0fed0093beb/routes/web.php)
  registers a dashboard and loads settings. TinyBuilder rc.2
  [limits patch export](https://github.com/MrPunyapal/TinyBuilder/blob/5a1e48d0168454b59726f3e77c375a32da29d3ac/rust/src/laravel_builder/preflight.rs#L169-L174)
  to two exact LF templates. Keep the existing routes and integrate manually.
- **Access.** The starter dashboard requires `auth` and `verified`.
  The [generated fragment](https://github.com/MrPunyapal/TinyBuilder/blob/5a1e48d0168454b59726f3e77c375a32da29d3ac/rust/src/laravel_builder.rs#L514-L527)
  requires `auth:web`. Decide whether the resource requires verified email.
  If so, confirm the web user implements
  [`MustVerifyEmail`](https://github.com/laravel/framework/blob/v13.49.0/src/Illuminate/Auth/Middleware/EnsureEmailIsVerified.php#L29-L38)
  and apply the requirement to the entire resource, including JSON requests.
  A dashboard link alone cannot enforce access.
- **Account deletion.** The [migration](https://github.com/MrPunyapal/TinyBuilder/blob/5a1e48d0168454b59726f3e77c375a32da29d3ac/rust/src/laravel_builder.rs#L421-L428)
  uses `restrictOnDelete()`. With foreign keys enforced, the database
  blocks deleting an owner with records. The starter's
  [account action](https://github.com/laravel/livewire-starter-kit/blob/4f798b4d1826595ca89f6a882505a0fed0093beb/resources/views/pages/settings/delete-user-modal.blade.php#L16-L24)
  calls logout before attempting deletion. Decide how to handle existing
  records, for example by explaining the restriction before logout.
  Do not silently switch to cascading deletion.

## Proposed walkthrough

1. Use a clean disposable checkout and test database with foreign keys
   enabled, standard bigint users and working web login. Record the installed
   Laravel version and check the dashboard and settings before integration.
2. Follow the [guided preview](../GUIDED_PREVIEW.md) through the read-only
   preflight for `ProjectTask` with Blade. Stop on exit 1. On exit 3 review
   the plan, migration order and possible route, table and class conflicts.
   Copy only the listed files to unused destinations.
3. Insert the plan's registration once in `routes/web.php`. For a verified-only
   resource on this starter, put it inside the dashboard's existing
   `auth` and `verified` group. Check `php artisan route:list -vv` for the
   intended middleware on every generated route. Review the diff, confirm
   the database target and run only the reviewed migration in isolation.
4. Sign in as owner A and open `/tinybuilder/project-tasks/manage`. Create,
   edit and delete a task. Check validation recovery and the JSON endpoints.
   Owner B must neither see nor change A's records, even by direct ID.
   A guest must be denied. If verification is required, an unverified
   account must also be denied through both interfaces.
5. Submit a valid browser form with the normal web middleware active.
   In a controlled HTTP check with the same authenticated session, omit
   both trusted origin evidence and the CSRF token. Expect rejection
   and no write. [Laravel 13](https://github.com/laravel/framework/blob/v13.49.0/src/Illuminate/Foundation/Http/Middleware/PreventRequestForgery.php#L94-L111)
   can accept a valid same-origin request without a token and skips this
   check during framework unit tests.
6. Test account deletion with and without owned records using throwaway
   accounts. Stop on an unhandled error or unintended loss. Roll back only
   the isolated migration, revert the integration in the disposable checkout
   and verify the original dashboard, settings and unrelated tables remain
   intact.

Record the reviewed versions, expected access and deletion policies, actual
outcomes and any manual fixes. An unresolved policy mismatch blocks use in
that application.
