"""Larger PHP file inventories for exact-owner ranking experiments."""

from .php_namespace_cases import task


DEVELOPMENT = (
    ("Fulfillment", "BoxPlanner", "groupOrders", 28, "job"),
    ("Billing", "ChargeBatch", "postCharges", 44, "policy"),
    ("Intake", "QueueRouter", "routeEntry", 60, "action"),
)
CONFIRMATION = (
    ("Transfer", "WireBatch", "settleTransfer", 28, "policy"),
    ("Tenant", "Provisioner", "assignTenant", 43, "action"),
    ("Catalogue", "StockBinder", "reconcileStock", 57, "job"),
    ("Dispatch", "LabelRouter", "printLabel", 72, "policy"),
    ("Invoices", "SettlementTask", "postInvoice", 86, "duplicate"),
    ("Shipping", "BookingWindow", "confirmSlot", 104, "action"),
)


def source(namespace, owner, method, value, layout):
    body = f"    public function {method}(): string {{\n        return '{value}';\n    }}"
    if layout == "policy":
        body = body.replace(": string {", ": string\n    {")
    prefix = "<?php\n"
    if layout == "job":
        prefix += "declare(strict_types=1);\n\n"
    text = f"{prefix}namespace {namespace};\n\nfinal class {owner} {{\n{body}\n}}\n"
    return text.replace("\n", "\r\n") if layout == "policy" else text


def fixtures(kind):
    layouts = DEVELOPMENT if kind == "development" else CONFIRMATION
    for domain, owner, method, count, layout in layouts:
        repo = domain.lower()
        primary = f"app/{domain}/Binding.php"
        historical = f"modules/{domain}/Archive.php"
        config = f"config/{repo}.php"
        exact = f"App\\Domain\\{domain}"
        legacy = f"App\\Legacy\\{domain}"
        sources = {
            primary: source(exact, owner, method, "primary-route", layout),
            historical: source(legacy, owner, method, "legacy-route", "job"),
            config: f"<?php\nreturn ['{repo}_max' => 80];\n",
        }
        for i in range(count):
            if i < 7:
                # High lexical scores from the filename and copied names. The
                # literal namespaces and declarations here are comment decoys.
                sources[f"app/{domain}/Reports/{owner}{method.title()}Definition{i}.php"] = (
                    f"<?php\nnamespace App\\Reports\\{domain};\n/*\n"
                    f"namespace {exact};\nclass {owner} {{\npublic function {method}() {{\n}}\n}}\n"
                    f"namespace {legacy};\n"
                    f"Definition: {owner} {method} {domain} AliasReader\n*/\n"
                    f"class Report{i} {{\n    public function show() {{\n        return {i};\n    }}\n}}\n"
                )
            elif i % 5 == 0:
                sources[f"docs/operations/record-{i}.md"] = (
                    f"# {domain} operations\n\nHistorical call to {owner}::{method}.\n"
                    f"Example namespaces: {exact}, {legacy}.\n"
                )
            else:
                paths = ("Http/Controllers", "Events", "Listeners", "Jobs")
                sources[f"app/{paths[i % len(paths)]}/Archive{i}.php"] = (
                    f"<?php\nnamespace App\\Operations;\nclass Archive{i} {{\n"
                    "    public function handle() {\n        return true;\n    }\n}\n"
                )

        candidates = [(primary, f"{exact}\\{owner}")]
        marks = [(primary, "primary-route")]
        if layout == "duplicate":
            other = f"app/{domain}/Compatibility.php"
            sources[other] = source(exact, owner, method, "duplicate-route", "action")
            candidates.append((other, f"{exact}\\{owner}"))
            marks.append((other, "duplicate-route"))
        yield repo, sources, (
            task(repo, sources, f"{repo}-primary", f"Find the definition of \\{exact}\\{owner}::{method}.",
                 "ambiguous" if len(candidates) > 1 else "single_in_context", tuple(candidates), tuple(marks)),
            task(repo, sources, f"{repo}-historical", f"Find the definition of {legacy}\\{owner}::{method}.",
                 "single_in_context", ((historical, f"{legacy}\\{owner}"),),
                 ((historical, "legacy-route"),)),
            task(repo, sources, f"{repo}-unsupported", f"Find the definition of {exact}\\AliasReader::{method}.",
                 "unresolved"),
            task(repo, sources, f"{repo}-config", f"Read {config} for the maximum.",
                 None, marks=((config, f"{repo}_max"),)),
        )
