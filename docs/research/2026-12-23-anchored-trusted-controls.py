"""Trusted, hand-authored oracle controls ONLY. No candidate input or model.

Run only on a disposable public-fixture checkout with the separately audited,
pinned evaluator lock. The test source was frozen before these references.
"""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import xml.etree.ElementTree as ET

root = Path(sys.argv[1]).resolve(strict=True)
evidence = Path(sys.argv[2]).resolve(strict=True)
manifest = json.loads((evidence.parent / "2026-12-23-anchored-edit-tasks.json").read_text())
assert manifest["schema"] == 1
assert manifest["source_commit"] == "59c77d038f47758417119c28d840025caa9aac6d"
assert [x["id"] for x in manifest["tasks"]] == ["I", "J", "K", "L"]
def digest(data):
    return hashlib.sha256(data).hexdigest()
original = {}
for path, pin in manifest["files"].items():
    file = (root / path).resolve(strict=True)
    assert file.is_relative_to(root)
    data = file.read_bytes()
    assert len(data) == pin["bytes"] and digest(data) == pin["sha256"], path
    original[path] = data

# Reference and wrong controls are independently authored trusted source changes,
# never model output. Only one line in one file; no arbitrary patch interpreter.
controls = {
    "I": ("app/Http/Controllers/ContactsController.php", "->paginate(10)",
          "->paginate(20)", "->paginate(19)"),
    "J": ("app/Models/Contact.php",
          "->orWhere('email', 'like', '%'.$search.'%')",
          "->orWhere('email', 'like', '%'.$search.'%')->orWhere('phone', 'like', '%'.$search.'%')",
          "->orWhere('email', 'like', '%'.$search.'%')->orWhere('city', 'like', '%'.$search.'%')"),
    "K": ("app/Models/Organization.php",
          "$query->where('name', 'like', '%'.$search.'%');",
          "$query->where(fn ($q) => $q->where('name', 'like', '%'.$search.'%')->orWhere('city', 'like', '%'.$search.'%'));",
          "$query->where('city', 'like', '%'.$search.'%');"),
    "L": ("app/Models/Contact.php",
          "$query->orderBy('last_name')->orderBy('first_name');",
          "$query->orderBy('first_name')->orderBy('last_name');",
          "$query->orderBy('first_name');"),
}
# Inertia 3 moved test page lookup from testing.page_paths to pages.paths.
# Preserve component existence checks; map the actual case-sensitive upstream
# path, including extensions, in this disposable evaluator only.
config_file = root / "config/inertia.php"
config_original = config_file.read_bytes()
assert digest(config_original) == "56040770f2e6544a5b7e168a75399ccfd7d0529e59be7277b395a1c67cc54989"
for path, expected in {
    "resources/js/Pages/Contacts/Index.vue": "91f6f04efd79a76120c4b4f7be86b9198b229e01bcb8b9c0d700c30fa178b186",
    "resources/js/Pages/Organizations/Index.vue": "b08ee74398d7589b50486e0a67e6146826b8ae1d7a53bb65427e86367f7f0919",
}.items():
    assert digest((root / path).read_bytes()) == expected
assert config_original.count(b"return [\n") == 1
config_modern = config_original.replace(
    b"return [\n",
    b"return [\n    'pages' => ['paths' => [resource_path('js/Pages')], 'extensions' => ['js','jsx','svelte','ts','tsx','vue']],\n",
    1,
)

test = root / "tests/Feature/AnchoredEditAcceptanceTest.php"
assert not test.exists()
test.write_bytes((evidence / "2026-12-23-AnchoredEditAcceptanceTest.php").read_bytes())
tmp = Path(os.environ["RUNNER_TEMP"]).resolve(strict=True)
env = {
    "PATH": os.environ["PATH"], "HOME": os.environ["HOME"],
    "APP_ENV": "testing", "APP_KEY": "base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
    "DB_CONNECTION": "sqlite", "DB_DATABASE": ":memory:",
    "CACHE_STORE": "array", "SESSION_DRIVER": "array", "MAIL_MAILER": "array",
    "QUEUE_CONNECTION": "sync", "BCRYPT_ROUNDS": "4",
}
def run(test_path, method=None, expect_pass=True, label="control"):
    junit = tmp / f"anchored-{label}.xml"
    assert not junit.exists()
    argv = ["php", "vendor/bin/phpunit", test_path, "--log-junit", str(junit), "--do-not-cache-result"]
    if method is not None:
        argv.extend(["--filter", method + "$"])
    p = subprocess.run(argv, cwd=root, env=env, capture_output=True, text=True, timeout=90)
    if not junit.is_file():
        raise RuntimeError(f"{label}: no JUnit, exit {p.returncode}; {p.stdout[-1800:]} {p.stderr[-1000:]}")
    xml = ET.parse(junit).getroot()
    cases = xml.findall(".//testcase")
    errors = xml.findall(".//error")
    failures = xml.findall(".//failure")
    skipped = xml.findall(".//skipped")
    if method:
        valid_count = len(cases) == 1 and cases[0].get("name", "").endswith(method)
    else:
        valid_count = len(cases) > 0
    good = valid_count and not errors and not skipped
    if expect_pass:
        good = good and p.returncode == 0 and not failures
    else:
        good = good and p.returncode == 1 and len(failures) == 1
    if not good:
        raise RuntimeError(f"{label}: cases={len(cases)} errors={len(errors)} failures={len(failures)} exit={p.returncode}; {p.stdout[-1800:]} {p.stderr[-1000:]}")
    print(f"{label}: tests={len(cases)} assertion_failures={len(failures)} expected={'pass' if expect_pass else 'fail'}", flush=True)
try:
    config_file.write_bytes(config_modern)
    # Preserve and verify native upstream behavior on the modern dependency harness.
    run("tests/Feature/ContactsTest.php", label="upstream_contacts")
    run("tests/Feature/OrganizationsTest.php", label="upstream_organizations")
    for task in manifest["tasks"]:
        case = task["id"]
        path, old, good, bad = controls[case]
        assert task["scope"] == [path]
        file = root / path
        base = original[path]
        old_b = old.encode()
        assert base.count(old_b) == 1
        for stage, replacement, expected in [("unmodified", None, False), ("reference", good, True), ("wrong", bad, False)]:
            try:
                assert file.read_bytes() == base
                if replacement is not None:
                    file.write_bytes(base.replace(old_b, replacement.encode(), 1))
                run(str(test.relative_to(root)), task["acceptance_test"], expected, f"{case}-{stage}")
            finally:
                file.write_bytes(base)
finally:
    config_file.write_bytes(config_original)
    assert config_file.read_bytes() == config_original
    test.unlink()
    for path, data in original.items():
        assert (root / path).read_bytes() == data, "fixture mutated"
print("TRUSTED CONTROL GATE PASS: four original failures, four reference passes, four wrong failures; no candidates")
