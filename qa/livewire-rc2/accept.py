"""Hosted, disposable fixture only. Run from the workflow workspace."""
import base64
import contextlib
import hashlib
import http.client
import http.cookies
import json
import os
from pathlib import Path
import re
import secrets
import sqlite3
import subprocess
import tempfile
import time
from urllib.parse import unquote, urlencode
from xml.etree import ElementTree

ROOT = Path.cwd()
APP = ROOT / "starter"
BUNDLE = ROOT / "bundle"
QA = Path(__file__).resolve().parent
ROUTES = APP / "routes/web.php"
MIGRATION = "database/migrations/2026_12_23_180003_create_tb_project_tasks_table.php"
RESOURCE = "/tinybuilder/project-tasks"
MANAGE = RESOURCE + "/manage"
REGISTER = "require __DIR__.'/tinybuilder/project-tasks.php';"


def check(ok, message):
    if not ok:
        raise RuntimeError(message)


def pinned(path, digest):
    check(path.is_file() and not path.is_symlink(), "Invalid fixture file")
    data = path.read_bytes()
    check(hashlib.sha256(data).hexdigest() == digest, f"Digest mismatch: {path.name}")
    return data


def integrate(original):
    pins = ROOT / "review/docs/research/evidence/tool-first-laravel-blade-v2/expected-bundles.json"
    oracle = json.loads(pinned(pins, "318f69dbcf0631e64a14f008475cdab06a71c6cbf445ff9ffadedd02d758d438"))
    expected = oracle["fixtures"]["project-tasks"]
    plan = json.loads(pinned(BUNDLE / "tinybuilder-plan.json", expected["plan_sha256"]))
    spec = pinned(pins.parent.parent / "tool-first-laravel-web/project-tasks.json",
                  "898b08590df31fc4d33427409de2bc2d80c4060d4ba0358f2bbdc58c88454e40")
    expected_spec = json.loads(spec)
    # The planner serializes omitted optional lengths as JSON null.
    for field in expected_spec["fields"]:
        field.setdefault("max_length", None)
    check(plan["spec"] == expected_spec, "Guide inputs differ from frozen ProjectTask spec")
    check(plan["registration"] == REGISTER and len(expected["files"]) == 5, "Wrong resource")
    check([file["path"] for file in plan["files"]] == [file["path"] for file in expected["files"]],
          "Unexpected generated paths")
    for item in expected["files"]:
        path = item["path"]
        data = pinned(BUNDLE / path, item["sha256"])
        check(len(data) == item["bytes"], "Unexpected generated file size")
        dest = APP / path
        dest.parent.mkdir(parents=True, exist_ok=True)
        with dest.open("xb") as output:
            output.write(data)
        pinned(dest, item["sha256"])
    anchor = b"    Route::view('dashboard', 'dashboard')->name('dashboard');\n"
    check(original.count(anchor) == 1 and ROUTES.read_bytes() == original, "Starter drift")
    ROUTES.write_bytes(original.replace(anchor, anchor + f"    {REGISTER}\n".encode()))
    print("Five pinned files installed, registration inside auth + verified", flush=True)
    return expected["files"]


@contextlib.contextmanager
def server(env):
    with tempfile.TemporaryFile() as log:
        process = subprocess.Popen(["php", "-S", "127.0.0.1:0", "-t", "public", "public/index.php"],
                                   cwd=APP, env=env, stdout=log, stderr=log)
        try:
            for _ in range(100):
                check(process.poll() is None, "Loopback server exited")
                match = re.search(rb"http://127\.0\.0\.1:(\d+)\) started", os.pread(log.fileno(), 2048, 0))
                if match and int(match[1]):
                    yield int(match[1])
                    return
                time.sleep(0.05)
            raise RuntimeError("Missing loopback listener")
        finally:
            process.terminate()
            try:
                process.wait(5)
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait(5)


class Browser:
    def __init__(self, port, account=None):
        self.port = port
        self.cookies = http.cookies.SimpleCookie()
        if account:
            token = self.token("/login")
            self.request("/login", 302, "POST", dict(email=account+"@example.test",
                                                     password="password", _token=token))

    def request(self, path, expected=200, method="GET", data=None, api=False, xsrf=False):
        headers = {"Accept": "application/json" if api else "text/html",
                   "Cookie": "; ".join(f"{k}={v.coded_value}" for k, v in self.cookies.items())}
        if xsrf:
            headers["X-XSRF-TOKEN"] = unquote(self.cookies["XSRF-TOKEN"].value)
        body = None
        if data is not None:
            headers["Content-Type"] = "application/x-www-form-urlencoded"
            body = urlencode(data)
        with contextlib.closing(http.client.HTTPConnection("127.0.0.1", self.port, timeout=10)) as client:
            client.request(method, path, body, headers)
            response = client.getresponse()
            check(response.status == expected, f"{method} {path}: {response.status}, expected {expected}")
            for name, value in response.getheaders():
                if name.lower() == "set-cookie":
                    self.cookies.load(value)
            raw = response.read(2_000_001)
            check(len(raw) <= 2_000_000, "Excessive response")
            if api and raw and expected < 300:
                return json.loads(raw)
            return raw.decode()

    def token(self, path):
        page = self.request(path)
        match = re.search(r'name="_token"\s+value="([^"]+)"', page)
        check(match, "Missing form CSRF token")
        return match[1]


def baseline(port):
    user = Browser(port, "alice")
    user.request("/dashboard")
    user.request("/settings/profile")
    user.request(MANAGE, 404)


def exercise(port):
    a, b = Browser(port, "alice"), Browser(port, "bob")
    a_token, b_token = a.token(MANAGE), b.token(MANAGE)
    fields = dict(title="AliceOnly", completed="0")
    a.request(RESOURCE, 419, "POST", fields, api=True)
    check(a.request(RESOURCE, api=True)["total"] == 0, "CSRF rejection wrote a row")
    a.request(RESOURCE, 302, "POST", dict(fields, _token=a_token))
    check("AliceOnly" in a.request(MANAGE), "Blade create missing")
    item = a.request(RESOURCE, api=True)["data"][0]
    path = RESOURCE + "/" + str(item["id"])
    check(a.request(path, api=True)["title"] == "AliceOnly", "Owner read failed")
    guest, pending = Browser(port), Browser(port, "pending")
    for client, code in [(guest, 401), (pending, 403)]:
        client.request(MANAGE, 302)
        client.request(RESOURCE, code, api=True)
        client.request(path, code, api=True)
    guest.request(RESOURCE, 401, "POST", dict(fields, _token=guest.token("/login")), True)
    pending.request(RESOURCE, 403, "POST", fields, api=True, xsrf=True)
    check("AliceOnly" not in b.request(MANAGE) and b.request(RESOURCE, api=True)["total"] == 0,
          "Cross-owner list leak")
    b.request(path, 404, api=True)
    b.request(path, 404, "PATCH", dict(title="Forbidden", _token=b_token), True)
    b.request(path, 404, "DELETE", dict(_token=b_token), True)
    a.request(MANAGE)
    a.request(path, 302, "POST", dict(title="RetryTitle", completed="invalid", _method="PATCH", _token=a_token))
    recovery = a.request(MANAGE)
    check('role="alert"' in recovery and recovery.count('value="RetryTitle"') == 1
          and 'value="RetryTitle"' in recovery.split("<article>")[-1], "Failed Blade edit recovery")
    a.request(path, 422, "PATCH", dict(title="", _token=a_token), True)
    check(a.request(path, api=True)["title"] == "AliceOnly", "Invalid edit persisted")
    updated = a.request(path, 200, "PATCH", dict(title="Edited", _token=a_token), True)
    check(updated["title"] == "Edited", "Edit failed")
    a.request(path, 204, "DELETE", dict(_token=a_token), True)
    a.request(path, 404, api=True)
    print("Loopback login, access, CSRF 419 + valid form, owner CRUD and validation passed", flush=True)

def snapshot(db):
    with contextlib.closing(sqlite3.connect(db)) as conn:
        check(not conn.execute("PRAGMA foreign_key_check").fetchall(), "Broken foreign keys")
        return [line for line in conn.iterdump() if "sqlite_sequence" not in line]


def starter_deletion_baseline(env, tmp):
    tests = {
        "test_user_can_delete_their_account",
        "test_correct_password_must_be_provided_to_delete_account",
    }
    report = tmp / "baseline.xml"
    isolated = dict(env, APP_ENV="testing", DB_DATABASE=":memory:", SESSION_DRIVER="array")
    print("BASELINE original ProfileUpdateTest on independent in-memory SQLite", flush=True)
    subprocess.run([
        "php", "vendor/bin/phpunit", "--no-configuration", "--bootstrap", "vendor/autoload.php",
        "--do-not-cache-result", "--fail-on-skipped", "--fail-on-incomplete", "--fail-on-empty-test-suite",
        "--filter", "/::(" + "|".join(sorted(tests)) + ")$/", "--log-junit", str(report),
        "tests/Feature/Settings/ProfileUpdateTest.php",
    ], cwd=APP, env=isolated, check=True, timeout=90)
    cases = ElementTree.parse(report).findall(".//testcase")
    check(len(cases) == 2 and {case.get("name") for case in cases} == tests
          and all(case.find(tag) is None for case in cases for tag in ("failure", "error", "skipped")),
          "Incomplete starter deletion baseline")
    assertions = sum(int(case.attrib["assertions"]) for case in cases)
    print(f"BASELINE deletion controls passed: {len(cases)} tests, {assertions} assertions", flush=True)


def deletion_checks(env, tmp):
    modal = APP / "resources/views/pages/settings/delete-user-modal.blade.php"
    starter_sha = "3406b5a480a8eabb5dd7d305d28286cd2ad7828ec9d068d5068f5836a23a4991"
    fixture_sha = "6dc6521e5ee0349535025b88e09b65fcfe359aba3af3b1c080f348290f2091a9"
    original = pinned(modal, starter_sha)
    corrected = pinned(QA / "guarded.blade.php", fixture_sha)

    def suite(phase, names):
        # Separate processes and compiled views prevent stale Livewire components across phases.
        views = tmp / phase
        views.mkdir()
        report = tmp / (phase + ".xml")
        testing = dict(env, APP_ENV="testing", SESSION_DRIVER="array", VIEW_COMPILED_PATH=str(views))
        subprocess.run([
            "php", "vendor/bin/phpunit", "--no-configuration", "--bootstrap", "vendor/autoload.php",
            "--do-not-cache-result", "--fail-on-skipped", "--fail-on-incomplete", "--fail-on-empty-test-suite",
            "--testdox", "--filter", "/::(" + "|".join(names) + ")$/", "--log-junit", str(report),
            str(QA / "DeletionTest.php"),
        ], cwd=APP, env=testing, check=True, timeout=90)
        cases = ElementTree.parse(report).findall(".//testcase")
        check(sorted(case.attrib["name"] for case in cases) == sorted(names)
              and all(case.find(tag) is None for case in cases for tag in ("failure", "error", "skipped")),
              f"Incomplete {phase} results")

    print("ORIGINAL negative control for #66 run 51951165220, job 160623195006", flush=True)
    suite("original", ["test_original_reproduces_observed_failure"])
    print("::warning::Original starter FAILED owned deletion policy: logout and SQLite FK exception reproduced.")
    pinned(modal, starter_sha)
    try:
        modal.write_bytes(corrected)
        pinned(modal, fixture_sha)
        print("FIXTURE ONLY: current-device logout after confirmed deletion", flush=True)
        suite("guarded", [
            "test_valid_password_without_tasks_deletes_and_signs_out",
            "test_wrong_password_keeps_account_and_login",
            "test_owned_tasks_require_a_handled_refusal_before_logout",
            "test_cancelled_delete_preserves_login",
            "test_task_added_during_delete_preserves_login",
            "test_unrelated_foreign_key_failure_propagates",
        ])
    finally:
        modal.write_bytes(original)
        pinned(modal, starter_sha)
        print("Restored pinned starter modal before rollback", flush=True)


def run(tmp):
    db = tmp / "fixture.sqlite"
    env = dict(PATH=os.environ["PATH"], HOME=str(tmp), APP_ENV="local", APP_DEBUG="false",
               APP_KEY="base64:"+base64.b64encode(secrets.token_bytes(32)).decode(),
               DB_CONNECTION="sqlite", DB_DATABASE=str(db), DB_FOREIGN_KEYS="true",
               SESSION_DRIVER="file", CACHE_STORE="array", QUEUE_CONNECTION="sync",
               MAIL_MAILER="array", BCRYPT_ROUNDS="4", LOG_CHANNEL="null")

    def php(*args):
        subprocess.run(["php", *args], cwd=APP, env=env, check=True, timeout=90)

    check(not (APP / ".env").exists() and not (APP / "bootstrap/cache/config.php").exists(),
          "Unexpected application configuration")
    original = ROUTES.read_bytes()
    php("artisan", "package:discover")
    starter_deletion_baseline(env, tmp)
    check(not db.exists(), "Baseline touched the integration database")
    db.touch(exist_ok=False)
    php("artisan", "migrate", "--no-interaction")
    php("-r", r"""
        require 'vendor/autoload.php';
        $app = require 'bootstrap/app.php';
        $app->make(Illuminate\Contracts\Console\Kernel::class)->bootstrap();
        if ((int) Illuminate\Support\Facades\DB::scalar('PRAGMA foreign_keys') !== 1) exit(1);
        foreach (['alice', 'bob', 'pending'] as $name) {
            App\Models\User::factory()->create(['email' => $name.'@example.test',
                'email_verified_at' => $name === 'pending' ? null : now()]);
        }
    """)
    with server(env) as port:
        baseline(port)
    print("BASELINE passed: authenticated dashboard, profile and absent resource", flush=True)
    before = snapshot(db)
    files = integrate(original)
    php("artisan", "migrate", "--path="+MIGRATION, "--no-interaction")
    try:
        php("artisan", "route:list", "-vv", "--path=tinybuilder/project-tasks")
        with server(env) as port:
            exercise(port)
        deletion_checks(env, tmp)
    finally:
        php("artisan", "migrate:rollback", "--path="+MIGRATION, "--step=1", "--no-interaction")
        check(snapshot(db) == before, "Rollback changed starter schema or data")
        ROUTES.write_bytes(original)
        for item in files:
            dest = APP / item["path"]
            pinned(dest, item["sha256"])
            dest.unlink()
        with server(env) as port:
            baseline(port)
        print("ROLLBACK passed: starter schema, data, dashboard, profile and routes restored", flush=True)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as directory:
        run(Path(directory))
