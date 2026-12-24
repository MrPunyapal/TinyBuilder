"""Wire one frozen trusted deterministic Blade resource into the disposable starter."""
from tool_first_blade_v2 import blade_v2, pinned, sha
import json
from pathlib import Path
import sys
root=Path(sys.argv[1]).resolve(strict=True)
directory=Path(sys.argv[2]).resolve(strict=True)
evidence=Path(sys.argv[3]).resolve(strict=True)
prior_pins = pinned(evidence / "expected-bundle.json", "ad2cf28e39368f8ef5525af8c58ad483a685efd020c40eb36e4427e661c720fe")
assert prior_pins["schema"] == 1 and prior_pins["generator"] == "a315342e4491395855f8c7d02a8d71afaa6c30cc"
assert prior_pins["plan_sha256"] == "25ab37ab8a8c636eb3ff5bea3f60ac671d7c2275d29f845eac268c7ed760f3c1"
pins = blade_v2(evidence, "project-tasks", prior_pins, prior_pins["plan_sha256"])
spec = pinned(evidence / "project-tasks.json", "898b08590df31fc4d33427409de2bc2d80c4060d4ba0358f2bbdc58c88454e40")
for field in spec["fields"]:
    field.setdefault("max_length", None)
raw=(directory/"tinybuilder-plan.json").read_bytes()
assert sha(raw)==pins["plan_sha256"]
plan=json.loads(raw)
assert plan["spec"] == spec
assert plan["kind"]=="laravel_crud_plan" and plan["spec"]["slug"]=="project-tasks" and plan["spec"]["web_ui"] is True
paths=["app/Models/TinyBuilder/ProjectTask.php","app/Http/Controllers/TinyBuilder/ProjectTaskController.php","database/migrations/2026_12_23_180003_create_tb_project_tasks_table.php","routes/tinybuilder/project-tasks.php","resources/views/tinybuilder/project-tasks.blade.php"]
assert [f["path"] for f in plan["files"]]==paths==[f["path"] for f in pins["files"]]
for artifact,pin in zip(plan["files"],pins["files"]):
    source=(directory/artifact["path"]).resolve(strict=True)
    assert source.is_relative_to(directory) and source.is_file()
    content=source.read_bytes()
    assert len(content)==artifact["bytes"]==pin["bytes"]
    assert sha(content)==artifact["sha256"]==pin["sha256"]
    assert artifact["content"].encode("utf-8")==content
    dest=(root/artifact["path"]).resolve()
    assert dest.is_relative_to(root) and not dest.exists()
    dest.parent.mkdir(parents=True,exist_ok=True)
    with dest.open("xb") as stream: stream.write(content)
route=root/"routes/web.php"
prior=b"<?php\n\nuse Illuminate\\Support\\Facades\\Route;\n\nRoute::get('/', function () {\n    return view('welcome');\n});\n\nrequire __DIR__.'/tinybuilder/inventory-items.php';\nrequire __DIR__.'/tinybuilder/reading-entries.php';\n"
assert route.read_bytes()==prior,"unexpected starter wiring"
require="require __DIR__.'/tinybuilder/project-tasks.php';"
assert plan["registration"]==require
# The official bare starter has no login flow. This test-only endpoint provides
# the expected login route for guest redirection; authenticated tests act as
# fixture users. No authentication UI is claimed by the generated resource.
route.write_bytes(prior+(require+"\nRoute::get('/login', static fn () => response('Fixture login endpoint', 401))->name('login');\n").encode())
with (root/"tests/Feature/ToolFirstBladeAcceptanceTest.php").open("xb") as stream:
    stream.write((evidence/"ToolFirstBladeAcceptanceTest.php").read_bytes())
with (root/"tests/Feature/ToolFirstBladeDiagnosticsTest.php").open("xb") as stream:
    stream.write((evidence/"ToolFirstBladeDiagnosticsTest.php").read_bytes())
with (root / "tests/Feature/ToolFirstBladeEditTest.php").open("xb") as stream:
    stream.write((evidence.parent / "tool-first-laravel-blade-v2" / "ToolFirstBladeEditTest.php").read_bytes())
print("ProjectTask v2 candidate plan and five files verified. Historical v1 pins checked separately.")
