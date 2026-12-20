"""Model-free development cases for byte-budgeted PHP method evidence."""

import argparse
import json
from pathlib import Path
from tempfile import TemporaryDirectory

from .excerpt_confirmation_cases import Case, Span
from .identity import sha256_file
from .multi_region_measure import check, compare_payload, payload_sha256, probe
from .php_namespace_measure import ARMS


BYTE_ARM = (*ARMS["namespace"], "--byte-budget-php")
FILE_BUDGET = 12 * 1024


def fixture(method, newline="\n"):
    lines = ["<?php", "namespace Lab;", "class Invoice {", *method, "}"]
    return newline.join(lines) + newline, (4, 3 + len(method))


def development():
    short = ["    public function close() {", "        return 'closed';", "    }"]
    long = ["    public function close() {", "        if ($this->pending) {",
            *(["            $this->advance();"] * 18), "        }",
            "        return 'closed';", "    }"]
    for name, method, style in (
        ("short", short, "\n"), ("long-nested", long, "\n"), ("long-crlf", long, "\r\n"),
    ):
        body, bounds = fixture(method, style)
        yield name, {"invoice.php": body}, {"invoice.php": bounds}, set(), "single_in_context"

    baseline = ["    public function close() {", "        return '';", "    }"]
    _, (first, last) = fixture(baseline)
    charge = len(("\n".join(baseline) + f"\n\n[lines {first}–{last}]\n").encode())
    budget_method = [baseline[0], f"        return '{'x' * (FILE_BUDGET - charge)}';", baseline[2]]
    fits, full_span = fixture(budget_method)
    oversize, _ = fixture([budget_method[0], budget_method[1].replace("';", "x';"), budget_method[2]])
    yield "exact-budget", {"invoice.php": fits}, {"invoice.php": full_span}, set(), "single_in_context"
    yield "one-byte-over", {"invoice.php": oversize}, {}, {"invoice.php"}, "single_in_context"

    compact, bounds = fixture(short)
    yield "ambiguous-omission", {"compact.php": compact, "oversize.php": oversize}, {"compact.php": bounds}, {
        "oversize.php"}, "ambiguous"
    yield "manifest-control", {"composer.json": '{\n  "name": "lab/invoice"\n}\n'}, {"composer.json": (2, 2)}, set(), None


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--lab", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    lab = args.lab.resolve(strict=True)
    rows = []
    with TemporaryDirectory() as tmp:
        for name, sources, expected, omitted, status in development():
            root = Path(tmp) / name
            root.mkdir()
            for path, body in sources.items():
                (root / path).write_bytes(body.encode("utf-8"))
            prompt = ("Find the definition of Lab\\Invoice::close." if status
                      else "Read composer.json and identify the package name.")
            case = Case(name, name, "development", prompt,
                        tuple(Span(path, first, last, False) for path, (first, last) in expected.items()))
            baseline = probe(lab, root, prompt, ARMS["namespace"])[0]
            trials = probe(lab, root, prompt, BYTE_ARM)
            candidate = trials[0]
            scored = check(candidate, case, sources)
            payload = compare_payload(candidate)
            stable = all(compare_payload(row) == payload for row in trials)
            resolution = candidate.get("php_resolution")
            if status:
                choices = resolution.get("candidates", []) if resolution else []
                passed = (resolution is not None and resolution["status"] == status
                          and {c["path"] for c in choices if c["evidence_included"]} == set(expected)
                          and {c["path"] for c in choices if c.get("evidence_omission") == "byte_budget"} == omitted
                          and {c["path"] for c in choices} == set(expected) | omitted
                          and {f["path"] for f in scored["files"]} == set(expected))
            else:
                passed = payload == compare_payload(baseline)
            rows.append({"case": name, "passed": passed and stable and all(scored["delivered"]) and not scored["violations"],
                         "scope_violations": scored["violations"], "baseline": baseline.get("php_resolution"),
                         "candidate": resolution, "files": scored["files"], "payload_sha256": payload_sha256(payload)})
    with args.output.open("x", encoding="utf-8") as out:
        json.dump({"lab_sha256": sha256_file(lab), "cases": rows}, out, indent=2)
        out.write("\n")
    for row in rows:
        print(row["case"], "PASS" if row["passed"] else "FAIL")
    return int(not all(row["passed"] for row in rows))


if __name__ == "__main__":
    raise SystemExit(main())
