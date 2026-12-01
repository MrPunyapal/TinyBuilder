"""Regression coverage for shared-mask evidence enforcement."""

from contextlib import redirect_stdout
from io import StringIO
import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

from benchmarks.declaration_retrieval_cases import DeclarationCase
from benchmarks.excerpt_confirmation_cases import Span
from benchmarks import multi_region_measure


class MultiRegionMeasureTest(unittest.TestCase):
    def test_shared_mask_payload_mismatch_is_archived_and_fails(self):
        def fixtures():
            path = "fixture.php"
            case = DeclarationCase("sample", "sample-short", "short", "Read fixture.php.",
                                   (Span(path, 1, 1, False),))
            yield "sample", {path: "<?php\n"}, (case,)

        def probe(_lab, _root, _prompt, flags):
            row = {
                "status": "selected",
                "elapsed_us": 200,
                "peak_rss_bytes": None,
                "incomplete": "--share-line-masks" in flags,
                "files": [{"path": "fixture.php", "complete": True, "bytes": 6,
                           "first_line": 1, "last_line": 1, "text": "<?php\n"}],
            }
            return [row] * 3

        with TemporaryDirectory() as temp:
            output = Path(temp) / "report.json"
            argv = ["measure", "--declarations", "--reuse-source", "--line-masks",
                    "--lab", str(Path(__file__).resolve()), "--output", str(output)]
            with (patch("sys.argv", argv), patch.object(multi_region_measure.php_line_mask_cases, "fixtures", fixtures),
                  patch.object(multi_region_measure, "probe", probe), redirect_stdout(StringIO())):
                self.assertEqual(multi_region_measure.main(), 1)
            report = json.loads(output.read_text(encoding="utf-8"))

        self.assertTrue(report["gate"]["scope_budgets_and_stability"])
        self.assertFalse(report["gate"]["identical_raw_evidence"])
        digests = report["cases"][0]["payload_sha256"]
        self.assertEqual(len(digests["reused"]), 9)
        self.assertEqual(len(digests["shared_masks"]), 9)
        self.assertNotEqual(digests["reused"], digests["shared_masks"])


if __name__ == "__main__":
    unittest.main()
