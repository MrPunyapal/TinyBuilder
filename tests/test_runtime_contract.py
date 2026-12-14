import copy
import tempfile
import unittest
from pathlib import Path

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

        logs = {}
        for name in ("rust", "python"):
            (directory / (name + ".log")).write_bytes(b"focused")
            logs[name] = rc.sha256(b"focused")
        report = rc.evidence(rc.BASE, dict.fromkeys(rc.TESTS + rc.PYTHON, "pass"), logs)
        raw = rc.encode(report)
        validate(raw, rc.BASE)
        with self.assertRaises(FileNotFoundError):
            validate(raw, rc.BASE, full=True)
        for name in ("acceptance", "compile", "doctor", "guidance", "guidance_tests"):
            (directory / (name + ".log")).write_bytes(b"full")
        with self.assertRaises(ValueError):
            validate(rc.encode(dict(report, suite="full")), rc.BASE, full=True)
        (directory / "python.log").write_bytes(b"changed")
        with self.assertRaises(ValueError):
            validate(raw, rc.BASE)
        (directory / "python.log").write_bytes(b"focused")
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
