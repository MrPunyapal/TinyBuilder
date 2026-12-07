"""Fresh development cases for explicit two-definition PHP retrieval."""

from dataclasses import dataclass
from .excerpt_confirmation_cases import Case, Span


@dataclass(frozen=True)
class DeclarationCase(Case):
    distractors: tuple[Span, ...] = ()


def declaration(owner, symbol, value):
    return (f"class {owner} {{", f"    public function {symbol}(): string {{",
            f"        return '{value}';", "    }", "}")


def fixtures():
    lineages = (
        ("refund", "app/Billing/Adjustments.php", "resolveRefund", (
            ("first", declaration("CardAdjustments", "resolveRefund", "card")),
            ("noise", ("/*", "function resolveRefund() {", "}", "*/")),
            ("second", declaration("CashAdjustments", "resolveRefund", "cash")),
        ), "Find both definitions of resolveRefund."),
        ("shipping", "app/Shipping/Labels.php", "print_label", (
            ("first", declaration("DomesticLabel", "print_label", "local")),
            ("noise", ('$message = "sample', "function print_label() {", '}";')),
            ("second", declaration("ExportLabel", "print_label", "export")),
        ), "Show two declarations of `print_label`."),
        ("intake", "app/Intake/Queue.php", "routeInput", (
            ("first", declaration("ManualQueue", "routeInput", "manual")),
            ("noise", ("// function routeInput() {", "$manual->routeInput();",
                       "$sample = 'function routeInput() {';")),
            ("distractor", declaration("BulkQueue", "routeInputBatch", "batch")),
            ("second", declaration("AutomaticQueue", "routeInput", "automatic")),
        ), "Locate both definitions of routeInput."),
        ("archive", "app/Archive/Transport.php", "flushIndex", (
            ("first", declaration("LocalTransport", "flushIndex", "local")),
            ("noise", ("/*", "function flushIndex() {", "}", "*/")),
            ("distractor", declaration("LegacyTransport", "flushIndexLegacy", "legacy")),
        ), "Find both definitions of flushIndex."),
        ("telemetry", "app/Telemetry/Metric.php", "sendMetric", (
            ("first", declaration("HttpMetric", "sendMetric", "http")),
            ("second", declaration("SocketMetric", "sendMetric", "socket")),
            ("third", declaration("SpoolMetric", "sendMetric", "spool")),
        ), "Find both definitions of sendMetric."),
        ("digest", "app/Newsletters/Queue.php", "sendDigest", (
            ("first", declaration("WeeklyQueue", "sendDigest", "weekly")),
            ("unsafe", ("$template = <<<EXAMPLE", "function sendDigest() {", "}", "EXAMPLE;")),
            ("second", declaration("MonthlyQueue", "sendDigest", "monthly")),
        ), "Find both definitions of sendDigest."),
    )
    for name, path, symbol, blocks, prompt in lineages:
        lines = ["<?php", ""]
        spans = {}
        for i, (label, content) in enumerate(blocks):
            if i:
                lines.extend(f"// Historical inventory entry {n:03d} and monthly maintenance notes."
                             for n in range(210 + 13 * i))
            first = len(lines) + 1
            lines.extend(content)
            spans[label] = Span(path, first + 1 if label in {"first", "second", "third"} else first,
                                first + 3 if label in {"first", "second", "third"} else len(lines), False)
        sources = {path: "\n".join(lines) + "\n",
                   "config/defaults.php": "<?php\nconst DEFAULT_RETRY_LIMIT = 3;\n"}
        positive = name in {"refund", "shipping", "intake"}
        required = (spans["first"], spans["second"]) if positive else (spans["first"],)
        distractors = tuple(spans[label] for label in ("noise", "distractor") if label in spans)
        yield name, sources, (
            DeclarationCase(name, f"{name}-pair", "distant" if positive else "fallback",
                            prompt, required, distractors if positive else ()),
            DeclarationCase(name, f"{name}-single", "single", f"Find one definition of {symbol}.", (spans["first"],)),
        )
