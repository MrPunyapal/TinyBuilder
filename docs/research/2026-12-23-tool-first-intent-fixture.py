"""Only wire the separately generated human-oracle bundle; no model proposal input."""
from tool_first_blade_v2 import blade_v2, pinned, sha
import json
from pathlib import Path
import sys

mode = sys.argv[1]
evidence = Path(sys.argv[2]).resolve(strict=True)
pilot = pinned(evidence / "pilot.json", "8a340ffd4db84727a44a1c71dedc0ad290048197790eaf276fe2bc370e470a5e")
assert pilot["task"] == "chore-tracker" and pilot["schema"] == 1
if mode == "spec":
    # This is the human-authored oracle frozen BEFORE inference.
    Path(sys.argv[3]).write_text(json.dumps(pilot["expected"], separators=(",", ":")), encoding="utf-8")
    sys.exit(0)
assert mode == "wire"
root = Path(sys.argv[3]).resolve(strict=True)
directory = Path(sys.argv[4]).resolve(strict=True)
observed = pinned(evidence / "result.json", "d288e1dd820426551f61bc5cfe8358c074453a62da42fc24d5d7a1a88f65300a")
assert observed["oracle_bundle_sha256"] == observed["actual_bundle_sha256"] == "f4c4cab9464058c83bc054845713444719322085a6f081f38af8becf1483c2ee"
pins = blade_v2(evidence, "chore-items", observed, observed["oracle_bundle_sha256"])
raw = (directory / "tinybuilder-plan.json").read_bytes()
assert sha(raw) == pins["plan_sha256"]
plan = json.loads(raw)
assert plan["spec"] == pilot["expected"] and plan["kind"] == "laravel_crud_plan"
paths = ["app/Models/TinyBuilder/ChoreItem.php", "app/Http/Controllers/TinyBuilder/ChoreItemController.php",
         "database/migrations/2026_12_23_180007_create_chore_items_table.php",
         "routes/tinybuilder/chore-items.php", "resources/views/tinybuilder/chore-items.blade.php"]
assert [f["path"] for f in plan["files"]] == paths == [f["path"] for f in pins["files"]]
for artifact, pin in zip(plan["files"], pins["files"]):
    source = (directory / artifact["path"]).resolve(strict=True)
    assert source.is_relative_to(directory) and source.is_file()
    content = source.read_bytes()
    assert len(content) == artifact["bytes"] == pin["bytes"]
    assert sha(content) == artifact["sha256"] == pin["sha256"]
    assert artifact["content"].encode("utf-8") == content
    dest = (root / artifact["path"]).resolve()
    assert dest.is_relative_to(root) and not dest.exists()
    dest.parent.mkdir(parents=True, exist_ok=True)
    with dest.open("xb") as stream:
        stream.write(content)
route = root / "routes/web.php"
prior = route.read_bytes()
assert prior.endswith(b"Route::get('/login', static fn () => response('Fixture login endpoint', 401))->name('login');\n")
registration = "require __DIR__.'/tinybuilder/chore-items.php';"
assert plan["registration"] == registration and registration.encode() not in prior
route.write_bytes(prior + (registration + "\n").encode())
with (root / "tests/Feature/ToolFirstIntentAcceptanceTest.php").open("xb") as stream:
    stream.write((evidence / "ToolFirstIntentAcceptanceTest.php").read_bytes())
print("ChoreItem v2 candidate plan and five files verified from pilot.expected. No replay of the v1 inference.")
