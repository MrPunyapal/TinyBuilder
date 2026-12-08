import unittest

from benchmarks.scripted_session_evidence import (
    SessionEvidenceError,
    validate_session_report,
)


class ScriptedSessionEvidenceTests(unittest.TestCase):
    def session_report(self):
        arms = ("single", "batch", "sequential", "plan_sequential", "curated_sequential")
        controls = ("abstention", "malformed", "stale", "ambiguous_overlap", "budget_exhaustion", "wrong")
        rows = []
        for arm in arms:
            for case_index in range(60):
                rows.append(self.row(f"case-{case_index}", arm, "reference"))
            for control in controls:
                rows.append(self.row("negative", arm, control))
        report = {
            "manifest_sha256": "8cc7b2da0a892acd9ec67cbd2d9ecb528e2618bc2223be016241d8617b5cf192",
            "semantic_observations": 0,
            "semantic_correctness": None,
            "round_limit_control": {"callbacks": 4, "fifth_denied": True},
            "trials": rows,
        }
        return report

    @staticmethod
    def row(case, arm, control):
        curated = int(arm == "curated_sequential")
        unsupported = int(arm == "single" and control == "abstention")
        return {
            "case": case, "arm": arm, "control": control,
            "status": "abstention_unsupported" if unsupported else "abstained",
            "semantic_correctness": None, "request_sha256": ["a" * 64],
            "attempted_edits": 0, "staged_edits": 0, "abstention_responses": 0,
            "session_ledger": {
                "attempted_rounds": 1 - curated, "budget_slots": 1,
                "budgeted_request_bytes": 1, "budgeted_output_tokens": 1024,
                "curated_slots": curated, "response_envelope_bytes_observed": 1,
                "response_content_bytes_observed": 0, "admitted_response_bytes": 1,
                "attempted_edits": 0, "attempted_edit_bytes": 0,
                "staged_edits": 0, "staged_edit_bytes": 0,
                "unparseable_edit_responses": int(control == "malformed" and arm not in
                    ("plan_sequential", "curated_sequential")),
                "malformed_responses": int(control == "malformed"),
                "abstentions": 0, "unsupported_abstentions": unsupported,
                "callback_failures": 0, "stale_before": 0,
                "stale_after": int(control == "stale"),
                "budget_rejections": int(control == "budget_exhaustion"),
                "denied_steps": 0, "request_sha256": ["a" * 64],
            },
        }

    def test_accepts_complete_session_ledger_shape(self):
        validate_session_report(self.session_report())

    def test_rejects_changed_callback_slot_denominator(self):
        report = self.session_report()
        report["trials"][0]["session_ledger"]["budget_slots"] = 5
        with self.assertRaisesRegex(SessionEvidenceError, "callback slots"):
            validate_session_report(report)

    def test_rejects_request_digest_drift(self):
        report = self.session_report()
        report["trials"][0]["session_ledger"]["request_sha256"][0] = "0" * 64
        with self.assertRaisesRegex(SessionEvidenceError, "request digest"):
            validate_session_report(report)

    def test_rejects_staged_edit_overstatement(self):
        report = self.session_report()
        report["trials"][0]["session_ledger"]["staged_edits"] += 1
        with self.assertRaisesRegex(SessionEvidenceError, "staged and attempted edits"):
            validate_session_report(report)


if __name__ == "__main__":
    unittest.main()
