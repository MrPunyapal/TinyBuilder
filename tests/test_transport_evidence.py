import ast
import fnmatch
import unittest
from pathlib import Path

from benchmarks.transport_evidence import (
    TransportEvidenceError,
    _validate_row,
)


class TransportEvidenceTests(unittest.TestCase):
    @staticmethod
    def fixture():
        session = {
            "budget_slots": 2,
            "attempted_rounds": 1,
            "curated_slots": 1,
            "budgeted_request_bytes": 1200,
            "budgeted_output_tokens": 2048,
            "response_envelope_bytes_observed": 100,
        }
        row = {
            "expected_wire_bytes": 202,
            "transport": {
                "slots": 2,
                "admitted_frames": 2,
                "transport_submissions": 1,
                "curated_slots": 1,
                "request_bytes": 1200,
                "requested_output_units": 2048,
                "response_wire_bytes_read": 202,
                "mock_prompt_units": 1024,
                "mock_output_units_observed": 64,
                "faults": [],
                "failure_stage": None,
            },
        }
        return row, session

    def test_independent_wire_and_fixed_mock_units(self):
        row, session = self.fixture()
        values = _validate_row(row, session)
        self.assertEqual(values["response_wire_bytes_read"], 202)
        self.assertEqual(values["mock_output_units_observed"], 64)

    def test_rejects_inconsistent_frame_count(self):
        row, session = self.fixture()
        row["transport"]["admitted_frames"] = 1
        with self.assertRaisesRegex(TransportEvidenceError, "accounting differs"):
            _validate_row(row, session)

    def test_rejects_mock_units_presented_as_real_tokens(self):
        row, session = self.fixture()
        row["transport"]["mock_output_units_observed"] = 2048
        with self.assertRaisesRegex(TransportEvidenceError, "accounting differs"):
            _validate_row(row, session)

    @unittest.skipUnless(
        (Path(__file__).parents[1] / ".github/workflows/mock-transport.yml").is_file(),
        "workflow configuration is not included in source distributions",
    )
    def test_workflow_covers_transport_verification_inputs(self):
        root = Path(__file__).parents[1]
        workflow = (root / ".github/workflows/mock-transport.yml").read_text(encoding="utf-8")
        block = workflow.split("    paths:\n", 1)[1].split("permissions:", 1)[0]
        patterns = [
            ast.literal_eval(line.strip()[2:])
            for line in block.splitlines()
            if line.strip()
        ]
        required = (
            "rust/Cargo.toml",
            "rust/Cargo.lock",
            "rust/src/project.rs",
            "rust/examples/matched_proposal_eval.rs",
            "rust/examples/support/mock_transport.rs",
            "rust/examples/support/scripted_session.rs",
            "benchmarks/coding_v1_corpus.py",
            "benchmarks/matched_proposal_eval.py",
            "benchmarks/scripted_session_evidence.py",
            "benchmarks/transport_evidence.py",
            "benchmarks/evidence_lanes.py",
            "docs/research/evidence/archives/pr32-corrected-mock-transport-evidence.zip",
            "tests/test_transport_evidence.py",
            ".github/workflows/mock-transport.yml",
            ".github/workflows/scripted-session.yml",
            ".github/workflows/two-lane-evidence.yml",
        )
        for path in required:
            with self.subTest(path=path):
                self.assertTrue(any(fnmatch.fnmatchcase(path, pattern) for pattern in patterns))


if __name__ == "__main__":
    unittest.main()
