import copy
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from benchmarks import runtime_contract as rc


class Controls(unittest.TestCase):
    def test_identity(self):
        raw = rc.encode(rc.FIXTURE)
        rc.check_fixture(raw)
        for field in rc.FIXTURE:
            with self.subTest(field=field):
                missing = dict(rc.FIXTURE)
                del missing[field]
                with self.assertRaises(ValueError):
                    rc.check_fixture(rc.encode(missing))
                with self.assertRaises(ValueError):
                    rc.check_fixture(rc.encode(dict(rc.FIXTURE, **{field: "substitute"})))
        for changed in ({"license_reviewed": False}, {"license_reviewed": 1},
                        {"libraries": {"fixture.lib": "0"*64}}, {"platform": "windows-arm64"},
                        {"model": "1"*64}, {"bytes": 4.0}, {"extra": True}):
            with self.assertRaises(ValueError):
                rc.check_fixture(rc.encode(dict(rc.FIXTURE, **changed)))
        with self.assertRaises(ValueError):
            rc.check_fixture(b'{"scope":"old",' + raw[1:])

    def test_accounting(self):
        self.assertEqual(rc.account()["request_sha256"],
                         "c5cb4322f2cdc1c899f71b8c77c6e13fc3c2ed91e7c73c8540b325faba063395")
        row = rc.account("\u03c0", ("first", "\u00e9"), context=28)
        self.assertEqual(row["source_bytes"], 2)
        self.assertEqual(row["observation_bytes"], [5, 2])
        self.assertEqual(row["mock_content_tokens"], 10)
        self.assertIsNone(row["tokenizer_tokens"])
        self.assertIsNone(row["server_usage"])
        self.assertIsNone(row["reasoning_tokens"])
        room = rc.MAX_REQUEST - rc.account("x")["request_bytes"] + 1
        self.assertEqual(rc.account("x"*room)["request_bytes"], rc.MAX_REQUEST)
        for kwargs in ({"prompt": " "}, {"context": 27}, {"truncated": True}, {"reserve": 0},
                       {"units": True}, {"units": None}, {"observations": ("",)*5},
                       {"source": "x"*(room+1)}, {"source": "\u03c0"*room}):
            with self.assertRaises(ValueError):
                rc.account(**kwargs)

    def test_usage(self):
        row = rc.account()
        valid = dict(prompt_tokens=12, completion_tokens=16, total_tokens=28)
        for usage, expected in [
                (valid, "complete"), (None, "missing"), ({}, "missing"),
                (dict(valid, total_tokens=30), "contradictory"),
                (dict(valid, prompt_tokens=11, total_tokens=27), "contradictory"),
                (dict(valid, completion_tokens=17, total_tokens=29), "overflow"),
                ({"prompt_tokens": 12}, "malformed")]:
            self.assertEqual(rc.mock_outcome(row, usage), expected)
        for value in (-1, 1.0, True, "12", None):
            self.assertEqual(rc.mock_outcome(row, dict(valid, prompt_tokens=value)), "malformed")
        self.assertEqual(rc.mock_outcome(row, valid, finish="length"), "incomplete")

        reply = {"model": "fixture-alias", "usage": valid, "choices": [
            {"index": 0, "finish_reason": "stop", "message": {"role": "assistant", "content": "OK"}}]}
        rc.check_mock_completion(rc.encode(reply), row)
        for change in ({"model": "foreign"}, {"extra": 0}, {"usage": None},
                       {"choices": reply["choices"] * 2}, {"choices": [{}]},
                       {"usage": dict(valid, total_tokens=1)}):
            with self.assertRaises(ValueError):
                rc.check_mock_completion(rc.encode(dict(reply, **change)), row)
        for raw in (b'{"model":"old",' + rc.encode(reply)[1:], b" " * (2*1024*1024+1)):
            with self.assertRaises(ValueError):
                rc.check_mock_completion(raw, row)

    def test_deadlines(self):
        for events, expected in [
                ([(0, "startup"), (5, "ready")], "timeout"),
                ([(1, "request"), (4, "partial")], "incomplete"),
                ([(1, "request"), (6, "complete")], "timeout"),
                ([(0, "cancel"), (1, "request")], "cancelled"),
                ([(1, "request"), (2, "cancel"), (2, "cancel"), (3, "complete")], "cancelled"),
                ([(0, "request"), (1, "complete"), (2, "shutdown"), (3, "cancel")], "cancelled"),
                ([(1, "request"), (4, "complete")], "complete")]:
            with self.subTest(trace=events):
                self.assertEqual(rc.terminal(events, 5), "cleanup_unverified")
                self.assertEqual(rc.terminal(events+[(7, "cleanup")], 5), expected)

        for events in [("complete",), ("request", "request"), ("request", "complete", "complete"),
                       ("partial",), ("request", "complete", "partial"), ("cancel", "bad")]:
            with self.assertRaises(ValueError):
                rc.terminal(list(enumerate(events + ("cleanup",))), 10)

    def test_report(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        directory = Path(temp.name)

        def validate(raw, head, **options):
            rc.validate(raw, head, directory, **options)

        rust = directory / "rust.log"
        python = directory / "python.log"
        count = len(rc.TESTS)
        body = (f"running {count} tests\n" +
                "".join(f"test {test} ... ok\n" for test in rc.TESTS) +
                f"test result: ok. {count} passed; 0 failed; 0 ignored; 0 measured; "
                "12 filtered out; finished in 0.10s\n")
        rust.write_text(body)
        py = ("".join(f"{test} (test_runtime_contract.Controls.{test}) ... ok\n"
                      for test in rc.PYTHON) + f"Ran {len(rc.PYTHON)} tests in 0.1s\n\nOK\n")
        python.write_text(py)
        logs = {path.stem: rc.inspect_job(path, 0) for path in (rust, python)}
        if rc.sys.platform == "win32":
            inventory = "identity::tests::locked_fixture_inventory"
            self.assertIn(inventory, rc.TESTS)
            rust.write_text(body.replace(inventory, "unrelated"))
            with self.assertRaises(ValueError):
                rc.inspect_job(rust, 0)
            rust.write_text(body)
        with self.assertRaises(ValueError):
            rc.inspect_job(python, 1)
        for bad in ("Ran 0 tests in 0.1s\n\nOK\n", py.split("Ran ")[0],
                    py.replace("Ran 5", "Ran 6")):
            python.write_text(bad)
            with self.assertRaises(ValueError):
                rc.inspect_job(python, 0)
        python.write_text(py)
        short = directory / "acceptance.log"
        short.write_text("test_a (suite) ... ok\nRan 1 test in 0.1s\n\nOK\n")
        with self.assertRaises(ValueError):
            rc.inspect_job(short, 0, full=True)
        compile_log = directory / "compile.log"
        compile_log.write_bytes(b"")
        self.assertIsNone(rc.inspect_job(compile_log, 0)["passed"])
        report = rc.evidence(rc.BASE, dict.fromkeys(rc.TESTS + rc.PYTHON, "pass"), logs)
        raw = rc.encode(report)
        for field, value in (("exit", 1), ("passed", 99), ("outcome", "failed")):
            bad = copy.deepcopy(report)
            bad["jobs"]["rust"][field] = value
            with self.assertRaises(ValueError):
                validate(rc.encode(bad), rc.BASE)
        validate(raw, rc.BASE)
        with self.assertRaises(ValueError):
            validate(raw, rc.BASE, full=True)
        for name in ("acceptance", "compile", "doctor", "guidance", "guidance_tests"):
            (directory / (name + ".log")).write_bytes(b"full")
        with self.assertRaises(ValueError):
            validate(rc.encode(dict(report, suite="full")), rc.BASE, full=True)
        python.write_text("different bytes\n" + py)
        with self.assertRaises(ValueError):
            validate(raw, rc.BASE)
        python.write_text(py)
        with self.assertRaises(ValueError):
            validate(raw, "a"*40)
        for key in ("runtime_evidence", "model_evidence", "semantic_correctness", "launch_authorized"):
            with self.assertRaises(ValueError):
                validate(rc.encode(dict(report, **{key: 1})), rc.BASE)
        for bad in (b'{"schema":1,' + raw[1:], raw+b" "*rc.MAX_REPORT, raw[:-1]):
            with self.assertRaises(ValueError):
                validate(bad, rc.BASE)
        for change in (lambda rows: rows.pop(), lambda rows: rows.append(rows[0]),
                       lambda rows: rows[0].update(kind="real_model"),
                       lambda rows: rows[0].update(observed="fail")):
            bad = copy.deepcopy(report)
            change(bad["cases"])
            with self.assertRaises(ValueError):
                validate(rc.encode(bad), rc.BASE)

    def test_combined_ancestry(self):
        # No checkout, runtime or user-selected pins in this synthetic Git graph.
        pins = {"59a9cd9623fdea507769987ac5a656dc7c39b816",
                "cc0493af8d9899eaf9585473423197adfc9f62ca",
                "1be3d217454f68dd8ee063a8faa5fcbeac50bdba"}
        self.assertEqual({rc.MAIN, rc.RUNTIME, rc.TUI}, pins)
        for missing in pins:
            def git(*args):
                self.assertEqual(args[:2], ("merge-base", "--is-ancestor"))
                self.assertEqual(args[3], "fixture-head")
                if args[2] == missing:
                    raise subprocess.CalledProcessError(1, args)
            with self.subTest(missing=missing), patch.object(rc, "git", git):
                with self.assertRaises(subprocess.CalledProcessError):
                    rc.combined_identity("fixture-head")

    def test_combined_delta(self):
        code = "rust/src/tui/mod.rs"
        vendor = "rust/vendor/crossterm/src/terminal/sys/unix.rs"
        lock = "rust/Cargo.lock"
        runner = "benchmarks/runtime_contract.py"
        old, new = ("100644 blob " + c * 40 for c in "ab")
        reviewed = dict.fromkeys((code, vendor, lock, runner), old)
        candidate = {**reviewed, runner: new}
        rc.check_delta(reviewed, candidate)
        for path in (*reviewed, "rust/vendor/crossterm/src/extra.rs", "docs/extra.md"):
            for replacement in (None, new, new.replace("100644", "100755"),
                                new.replace("100644", "120000")):
                if (path == runner and replacement == new) or (path not in reviewed and not replacement):
                    continue
                changed = candidate.copy()
                if replacement:
                    changed[path] = replacement
                else:
                    del changed[path]
                with self.subTest(path=path, replacement=replacement), self.assertRaises(ValueError):
                    rc.check_delta(reviewed, changed)

    def combined_fixture(self):
        # Exercise full discovery floors and named controls without running any tests.
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        directory = Path(tmp.name)
        required = rc.required(True, True)
        logs = {}
        for job, count in (("rust", 100), ("python", 300), ("acceptance", 30), ("guidance_tests", 6)):
            names = list(required.get(job, ()))
            names.extend(f"filler_{i}" for i in range(count - len(names)))
            if job == "rust":
                text = (f"running {count} tests\n" +
                        "".join(f"test {name} ... ok\n" for name in names) +
                        f"test result: ok. {count} passed; 0 failed; 0 ignored; "
                        "0 measured; 0 filtered out; finished in 0.1s\n")
            else:
                text = "".join(f"{name} ({rc.NOTICE_TESTS.get(name, 'test_runtime_contract.Controls')}"
                               f".{name}) ... ok\n" for name in names)
                text += f"Ran {count} tests in 0.1s\n\nOK\n"
            (directory / (job + ".log")).write_bytes(text.encode())
        (directory / "compile.log").write_bytes(b"")
        (directory / "doctor.log").write_bytes(b"Project root: fixture")
        (directory / "guidance.log").write_bytes(b"Agent guidance metadata, index and relative links: pass")
        for path in directory.glob("*.log"):
            logs[path.stem] = rc.inspect_job(path, 0, full=True, combined=True)
        identity = {"tree": "test-tree", "scope_sha256": "test-scope", "lock_checkout_sha256": "test-lock",
                    "scope": {"runtime_candidate": rc.RUNTIME, "tui_candidate": rc.TUI,
                              "integrated_base": rc.MAIN, "vendor_tree": rc.VENDOR,
                              "lock_git_sha256": rc.LOCK}}
        report = rc.evidence("fixture", dict.fromkeys(sum(required.values(), ()), "pass"),
                             logs, full=True, identity=identity)
        return directory, report, identity

    def test_combined_inventory(self):
        directory, _, _ = self.combined_fixture()
        for job, test in [("rust", "tui::tests::semantic_frames_resize_scroll_and_clear"),
                          ("rust", "explicit_capabilities_only"),
                          ("rust", "runtime::contract::cancel_by_dropping_owner"),
                          ("python", "test_combined_report"), ("acceptance", "test_vendor_notice")]:
            path = directory / (job + ".log")
            original = path.read_bytes()
            for fake in [original.replace(test.encode(), b"unrelated"),
                         original.replace(b" ... ok", b" ... FAILED", 1),
                         original + b"test hidden ... FAILED\n"]:
                path.write_bytes(fake)
                with self.subTest(job=job, test=test), self.assertRaises(ValueError):
                    rc.inspect_job(path, 0, full=True, combined=True)
            path.write_bytes(original)

    def test_combined_report(self):
        directory, report, identity = self.combined_fixture()

        def validate(value):
            rc.validate(rc.encode(value), "fixture", directory, full=True, identity=identity)

        self.assertEqual(report["schema"], 6)
        validate(report)
        for key in ("tree", "scope_sha256", "lock_checkout_sha256", *identity["scope"]):
            bad = copy.deepcopy(report)
            binding = bad["combined"]
            (binding if key in binding else binding["scope"])[key] = "stale"
            with self.subTest(key=key), self.assertRaises(ValueError):
                validate(bad)
        for change in ({"schema": 5}, {"source": rc.RUNTIME}, {"cases": report["cases"][:-1]},
                       {"launch_authorized": True}, {"model_evidence": {}}, {"failures": {}}):
            with self.assertRaises(ValueError):
                validate({**report, **change})
        for key, value in (("exit", 1), ("outcome", "failed"), ("passed", 101)):
            bad = copy.deepcopy(report)
            bad["jobs"]["rust"][key] = value
            with self.assertRaises(ValueError):
                validate(bad)
        for name in report["jobs"]:
            path = directory / (name + ".log")
            original = path.read_bytes()
            path.unlink()
            with self.assertRaises(FileNotFoundError):
                validate(report)
            path.write_bytes(b"changed\n" + original)
            with self.assertRaises(ValueError):
                validate(report)
            path.write_bytes(original)
