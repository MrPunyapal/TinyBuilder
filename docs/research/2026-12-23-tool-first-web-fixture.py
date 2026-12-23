"""Wire one frozen trusted deterministic Blade resource into the disposable starter."""
import hashlib
import json
from pathlib import Path
import sys
root=Path(sys.argv[1]).resolve(strict=True)
directory=Path(sys.argv[2]).resolve(strict=True)
evidence=Path(sys.argv[3]).resolve(strict=True)
pins=json.loads((evidence/"expected-bundle.json").read_bytes())
assert pins["schema"]==1 and pins["generator"]=="a315342e4491395855f8c7d02a8d71afaa6c30cc"
def sha(data): return hashlib.sha256(data).hexdigest()
raw=(directory/"tinybuilder-plan.json").read_bytes()
assert sha(raw)==pins["plan_sha256"]
plan=json.loads(raw)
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
print("Web resource: five exact cross-host output hashes verified; fixture-only login route added.")
