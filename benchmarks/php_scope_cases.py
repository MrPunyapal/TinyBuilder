"""Independent PHP sources for scoped lookup and window-boundary experiments."""

from .declaration_retrieval_cases import DeclarationCase
from .excerpt_confirmation_cases import Span


DEVELOPMENT = (
    ("Forecast", "scheduleRun", "publication"),
    ("Rebate", "applyDiscount", "approval"),
    ("Dispatch", "prepareLabel", "routing"),
    ("Enroll", "confirmAccess", "verification"),
)

CONFIRMATION = (
    ("Transfer", "settleBatch", "settlement"),
    ("Catalogue", "syncStock", "inventory"),
    ("Lease", "renewLease", "renewal"),
    ("Media", "publishClip", "delivery"),
    ("Support", "resolveTicket", "escalation"),
    ("Tax", "calculateRate", "review"),
    ("Audit", "exportTrail", "retention"),
    ("Consent", "recordChoice", "validation"),
)


def fixtures(kind):
    for index, (name, symbol, topic) in enumerate(DEVELOPMENT if kind == "development" else CONFIRMATION):
        repo = name.lower()
        path = f"app/Domain/{name}/Workflow.php"
        config = f"config/{repo}.php"
        prefix = ["<?php", "", f"namespace App\\{name};", ""]
        lines = prefix + ["class Interactive {", f"    public function {symbol}(): string {{",
                          "        return 'direct';", "    }", "}"]
        early = Span(path, 6, 8, False)
        lines.extend(f"// archived operations ledger {n:03d} with inventory records and seasonal guidance."
                     for n in range(190 + index * 14))
        lines.extend([f"// {name} {topic} handbook requires the lead reviewer.", ""])
        guide = Span(path, len(lines) - 1, len(lines) - 1, True)
        if index % 2 == 0:
            lines.extend(["/*", "class Automated {", f"public function {symbol}() {{",
                          "}", "}", "*/"])
        lines.extend(f"// warehouse records and project history section {n:03d} with archived inventory."
                     for n in range(190 + index * 9))
        lines.extend(["final class Automated", "{"] if index % 2 else ["class Automated {"])
        first = len(lines) + 1
        lines.append(f"    public function {symbol}(): string" + (" {" if index % 2 == 0 else ""))
        if index % 2:
            lines.append("    {")
        lines.extend(["        return 'queued';", "    }", "}"])
        late = Span(path, first, len(lines) - 1, False)
        sep = "\r\n" if index % 3 == 1 else "\n"
        source = sep.join(lines) + ("" if index % 3 == 2 else sep)
        sources = {
            path: source,
            config: f"<?php\nreturn ['{repo}_deadline' => 7];\n",
            **{f"app/Archive/{name}History{n}.php": "<?php\n// archival maintenance log\n"
               for n in range(5 + index)},
        }
        yield repo, sources, (
            DeclarationCase(repo, f"{repo}-qualified", "qualified",
                            f"Find the definition of Automated::{symbol}.", (late,), (early,)),
            DeclarationCase(repo, f"{repo}-mixed", "mixed",
                            f"Find the Interactive {symbol} implementation and the {name} {topic} handbook rule.",
                            (early, guide)),
            DeclarationCase(repo, f"{repo}-short", "short",
                            f"Read {config} for the deadline.", (Span(config, 2, 2, False),)),
        )
