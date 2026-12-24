"""QA-only identity checks for trusted, human-authored Laravel fixtures."""
import hashlib
import json

if not __debug__:
    raise RuntimeError("Fixture verification requires Python assertions")


def sha(data):
    return hashlib.sha256(data).hexdigest()


def pinned(path, digest):
    data = path.read_bytes()
    assert sha(data) == digest, f"unexpected fixture bytes: {path.name}"
    return json.loads(data)


def blade_v2(evidence, slug, prior, prior_digest):
    oracle = pinned(
        evidence.parent / "tool-first-laravel-blade-v2" / "expected-bundles.json",
        "318f69dbcf0631e64a14f008475cdab06a71c6cbf445ff9ffadedd02d758d438",
    )
    assert oracle["schema"] == 1 and oracle["blade_version"] == 2
    assert oracle["status"] == "candidate-model-free-only"
    current = oracle["fixtures"][slug]
    assert current["previous_plan_sha256"] == prior_digest != current["plan_sha256"]
    assert len(current["files"]) == len(prior["files"]) == 5
    for old, new in zip(prior["files"], current["files"]):
        assert old["path"] == new["path"]
        if old["path"].endswith(("Controller.php", ".blade.php")):
            assert old["sha256"] != new["sha256"]
        else:
            assert old == new
    return current
