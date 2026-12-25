"""Trusted deterministic builder fixtures ONLY. No model, candidate input, or production project.
Verify cross-host byte identity before wiring just two fixed public test resources.
"""
import hashlib
import json
from pathlib import Path
import sys

root=Path(sys.argv[1]).resolve(strict=True)
bundles=Path(sys.argv[2]).resolve(strict=True)
evidence=Path(sys.argv[3]).resolve(strict=True)
pins=json.loads((evidence/"expected-bundles.json").read_bytes())
assert pins["schema"]==1 and pins["generator"]=="04ab712c7e6e1edc29826fffe7681a61f1ba82e4"
assert [x["fixture"] for x in pins["fixtures"]]==["inventory","reading"]
expected={
    "inventory":("inventory-items",["app/Models/TinyBuilder/InventoryItem.php","app/Http/Controllers/TinyBuilder/InventoryItemController.php","database/migrations/2026_12_23_180001_create_tb_inventory_items_table.php","routes/tinybuilder/inventory-items.php"]),
    "reading":("reading-entries",["app/Models/TinyBuilder/ReadingEntry.php","app/Http/Controllers/TinyBuilder/ReadingEntryController.php","database/migrations/2026_12_23_180002_create_tb_reading_entries_table.php","routes/tinybuilder/reading-entries.php"])
}
def sha(data): return hashlib.sha256(data).hexdigest()
registrations=[]
for fixture in pins["fixtures"]:
    name=fixture["fixture"]; slug,paths=expected[name]
    directory=(bundles/name).resolve(strict=True)
    assert directory.is_relative_to(bundles)
    raw=(directory/"tinybuilder-plan.json").read_bytes()
    assert sha(raw)==fixture["plan_sha256"],f"{name} plan differs across platforms"
    plan=json.loads(raw)
    assert plan["kind"]=="laravel_crud_plan" and plan["schema"]==1
    assert plan["spec"]["slug"]==slug
    require=f"require __DIR__.'/tinybuilder/{slug}.php';"
    assert plan["registration"]==require
    assert [f["path"] for f in plan["files"]]==paths==[f["path"] for f in fixture["files"]]
    for artifact,pin in zip(plan["files"],fixture["files"]):
        path=artifact["path"];source=(directory/path).resolve(strict=True)
        assert source.is_file() and source.is_relative_to(directory)
        content=source.read_bytes()
        assert len(content)==artifact["bytes"]==pin["bytes"]
        assert sha(content)==artifact["sha256"]==pin["sha256"]
        assert artifact["content"].encode("utf-8")==content
        dest=(root/path).resolve()
        assert dest.is_relative_to(root)
        if name=="inventory":
            # Keep the actual Git-applied bytes for HTTP, owner and rollback tests.
            assert dest==root/path and dest.is_file() and dest.read_bytes()==content
            continue
        assert not dest.exists()
        dest.parent.mkdir(parents=True,exist_ok=True)
        with dest.open("xb") as stream: stream.write(content)
    registrations.append(require)
    print(f"{name}: four exact cross-host bundle hashes verified",flush=True)
route=root/"routes/web.php"
original=b"<?php\n\nuse Illuminate\\Support\\Facades\\Route;\n\nRoute::get('/', function () {\n    return view('welcome');\n});\n"
assert route.read_bytes()==original+(registrations[0]+"\n").encode(),"unexpected guided registration"
with route.open("ab") as stream: stream.write((registrations[1]+"\n").encode())
test=root/"tests/Feature/ToolFirstCrudAcceptanceTest.php"
with test.open("xb") as stream: stream.write((evidence/"ToolFirstCrudAcceptanceTest.php").read_bytes())
print("Wired only two reviewed deterministic resources in disposable starter.")
