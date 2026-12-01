"""Fresh PHP development fixtures for token-mask reuse and retrieval limits."""

from .declaration_retrieval_cases import DeclarationCase
from .excerpt_confirmation_cases import Span


LAYOUTS = (
    ("membership", "app/Actions/Membership/Renew.php", "renewAccess", "signature", "CRLF"),
    ("fulfillment", "app/Services/Fulfillment/Shipment.php", "releaseShipment", "signature", "LF"),
    ("analytics", "app/Reports/ConversionTrail.php", "recordConversion", "signature", "NO_FINAL_LF"),
    ("collections", "app/Domain/Collections/PostReceipt.php", "post_receipt", "signature", "LF"),
    ("returns", "app/Services/Returns/Window.php", "resolveWindow", "multiline", "LF"),
    ("signals", "app/Console/Commands/PublishAlert.php", "publishAlert", "class-qualified", "LF"),
    ("settlement", "app/Billing/CreditPolicy.php", "applyCredit", "documentation", "LF"),
    ("audit", "app/Services/Audit/ChangeTrail.php", "writeTrail", "three-matches", "LF"),
)


def fixtures():
    for index, (name, path, symbol, shape, encoding) in enumerate(LAYOUTS):
        lines = ["<?php", "", f"namespace App\\{name.title()};", ""]
        spans = {}
        for block in ("early", "guide", "late"):
            if block != "early":
                lines.extend(f"// Historical record {n:03d} with archived workflow notes and inventory detail."
                             for n in range(170 + index * 22))
            start = len(lines) + 1
            if block == "guide":
                lines.append(f"// {name} handbook: escalation requires a second reviewer.")
                spans[block] = Span(path, start, start, True)
                if shape == "three-matches":
                    lines.extend(["class Legacy {", f"    public function {symbol}() {{", "    }", "}"])
                continue
            owner = "Interactive" if block == "early" else "Scheduled"
            subject = "queue" if block == "early" else "batch"
            lines.append(f"class {owner} {{")
            signature = f"    public function {symbol}()"
            if block == "late" and shape == "multiline":
                lines.extend([f"    public function {symbol}(", "        string $reason,", "    ) {"])
            elif index % 2:
                lines.extend([signature + ": string", "    {"])
            else:
                lines.append(signature + ": string {")
            lines.append(f"        return '{subject}';")
            lines.extend(["    }", "}"])
            spans[block] = Span(path, start + 1, len(lines) - 1, False)
        separator = "\r\n" if encoding == "CRLF" else "\n"
        body = separator.join(lines) + ("" if encoding == "NO_FINAL_LF" else separator)
        config = f"config/{name}.php"
        sources = {
            path: body,
            config: f"<?php\nreturn ['{name}_retry_interval' => 30];\n",
            **{f"app/Archive/History{n}.php": f"<?php\n// {name} archival inventory entry {n}.\n"
               for n in range(4 + index)},
        }
        if shape == "signature":
            pair_prompt, family = f"Find both definitions of {symbol}.", "supported-pair"
        elif shape == "class-qualified":
            pair_prompt, family = f"Find the definition of Scheduled::{symbol}.", "qualified"
        elif shape == "documentation":
            pair_prompt, family = f"Find the Interactive {symbol} implementation and the {name} handbook escalation rule.", "mixed"
        else:
            pair_prompt, family = f"Find both definitions of {symbol}.", "unsupported"
        needed = (spans["early"], spans["guide"]) if family == "mixed" else (spans["early"], spans["late"])
        if family == "qualified":
            needed = (spans["late"],)
        if shape == "three-matches":
            pos = spans["guide"].first
            needed += (Span(path, pos + 2, pos + 3, False),)
        yield name, sources, (
            DeclarationCase(name, f"{name}-pair", family, pair_prompt, needed),
            DeclarationCase(name, f"{name}-guide", "documentation",
                            f"Find the {name} handbook escalation and second reviewer rule.", (spans["guide"],)),
            DeclarationCase(name, f"{name}-config", "short",
                            f"Read {config} for the retry interval.", (Span(config, 2, 2, False),)),
        )
