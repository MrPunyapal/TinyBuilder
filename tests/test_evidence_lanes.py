import copy
import unittest

from benchmarks.evidence_lanes import (
    EVIDENCE,
    EvidenceError,
    EXPECTED_REPORT_SHA256,
    load_json,
    sha256,
    validate_report,
)


class EvidenceLaneTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.report_bytes = (EVIDENCE / "matched-report.json").read_bytes()
        cls.report = load_json(cls.report_bytes, "test report")

    def test_preserved_report_identity_and_denominators(self):
        self.assertEqual(sha256(self.report_bytes), EXPECTED_REPORT_SHA256)
        validate_report(self.report)

    def test_duplicate_json_keys_fail_closed(self):
        with self.assertRaisesRegex(EvidenceError, "duplicate JSON key"):
            load_json(b'{"semantic_observations":0,"semantic_observations":0}', "duplicate")

    def test_missing_trial_fails_closed(self):
        report = copy.deepcopy(self.report)
        report["trials"].pop()
        with self.assertRaisesRegex(EvidenceError, "330 frozen rows"):
            validate_report(report)

    def test_duplicate_trial_key_fails_closed(self):
        report = copy.deepcopy(self.report)
        report["trials"][1]["case"] = report["trials"][0]["case"]
        report["trials"][1]["arm"] = report["trials"][0]["arm"]
        report["trials"][1]["control"] = report["trials"][0]["control"]
        with self.assertRaisesRegex(EvidenceError, "duplicated"):
            validate_report(report)

    def test_semantic_observations_must_remain_null_and_zero(self):
        report = copy.deepcopy(self.report)
        report["semantic_observations"] = 1
        with self.assertRaisesRegex(EvidenceError, "observation count"):
            validate_report(report)

    def test_fifth_callback_must_remain_denied(self):
        report = copy.deepcopy(self.report)
        report["round_limit_control"]["fifth_denied"] = False
        with self.assertRaisesRegex(EvidenceError, "fifth-callback"):
            validate_report(report)


if __name__ == "__main__":
    unittest.main()
