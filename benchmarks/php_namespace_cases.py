"""Independently laid out PHP retrieval tasks. PHP files are inert string fixtures."""

from dataclasses import dataclass
from .excerpt_confirmation_cases import Case, Span


@dataclass(frozen=True)
class OwnerCase(Case):
    resolution: str | None
    candidates: tuple[tuple[str, str], ...] = ()


def task(repo, sources, label, prompt, resolution, candidates=(), marks=()):
    spans = []
    for path, marker in marks:
        matching = [i for i, line in enumerate(sources[path].splitlines(), 1) if marker in line]
        if len(matching) != 1:
            raise ValueError(f"Ambiguous grader marker for {repo}/{label}")
        spans.append(Span(path, matching[0], matching[0], False))
    return OwnerCase(repo, label, resolution or "control", prompt, tuple(spans), resolution, candidates)


def fixtures():
    repo = "payments"
    north, south = "app/Transfers/Wire/Launcher.php", "app/Transfers/Card/Launcher.php"
    sources = {
        north: """<?php
namespace Transfers\\Wire;
class Temporary {
    function startJob() {
        return 'temporary';
    }
}
""" + "// incident follow-up and archived settlement note\n" * 300 + """final class Launcher
{
    public function startJob(): string
    {
        return 'wire-session';
    }
}
""",
        south: """<?php
namespace Transfers\\Card;

final class Launcher {
    public function startJob(): string {
        return 'card-session';
    }
}
""",
        "config/payment.php": "<?php\nreturn ['payment_limit' => 50];\n",
    }
    yield repo, sources, (
        task(repo, sources, "wire-owner", r"Find the definition of \Transfers\Wire\Launcher::startJob.",
             "single_in_context", ((north, r"Transfers\Wire\Launcher"),), ((north, "wire-session"),)),
        task(repo, sources, "card-owner", r"Show the definition of Transfers\Card\Launcher::startJob.",
             "single_in_context", ((south, r"Transfers\Card\Launcher"),), ((south, "card-session"),)),
        task(repo, sources, "launcher-ambiguous", "Find the definition of Launcher::startJob.",
             "ambiguous", ((north, r"Transfers\Wire\Launcher"), (south, r"Transfers\Card\Launcher")),
             ((north, "wire-session"), (south, "card-session"))),
        task(repo, sources, "payment-control", "Read config/payment.php for the payment limit.",
             None, marks=(("config/payment.php", "payment_limit"),)),
    )

    repo = "stock"
    actual, decoy = "src/Inbound/StockReader.php", "support/InventoryNotes.php"
    sources = {
        actual: """<?php
declare(strict_types=1);
namespace Warehouse\\Inbound;

final class StockReader extends BaseReader
{
    protected function quantity(): int
    {
        return 47;
    }
}
""".replace("\n", "\r\n"),
        decoy: """<?php
/*
namespace Warehouse\\Inbound;
class StockReader {
    public function quantity() {
        return 9;
    }
}
*/
namespace Warehouse\\Docs;

class InventoryNotes {
    public function quantity() {
        return 12;
    }
}
""",
    }
    yield repo, sources, (
        task(repo, sources, "inbound-owner", r"Locate the definition of Warehouse\Inbound\StockReader::quantity.",
             "single_in_context", ((actual, r"Warehouse\Inbound\StockReader"),), ((actual, "return 47"),)),
        task(repo, sources, "inbound-short-name", "Find the definition of StockReader::quantity.",
             "single_in_context", ((actual, r"Warehouse\Inbound\StockReader"),), ((actual, "return 47"),)),
        task(repo, sources, "comment-owner", r"Find the definition of Warehouse\Docs\StockReader::quantity.",
             "unresolved"),
    )

    repo = "boot"
    direct, namespaced = "legacy/Bootstrapper.php", "services/Bootstrapper.php"
    sources = {
        direct: """<?php
class Bootstrapper {
    public static function setup() {
        $value = 'local-global';
        return $value;
    }
}""",
        namespaced: """<?php
namespace Deploy;
class Bootstrapper {
    public static function setup() {
        return 'shared-deploy';
    }
}
""",
    }
    yield repo, sources, (
        task(repo, sources, "global-owner", r"Find the definition of \Bootstrapper::setup.",
             "single_in_context", ((direct, "Bootstrapper"),), ((direct, "local-global"),)),
        task(repo, sources, "deploy-owner", r"Find the definition of Deploy\Bootstrapper::setup.",
             "single_in_context", ((namespaced, r"Deploy\Bootstrapper"),), ((namespaced, "shared-deploy"),)),
        task(repo, sources, "global-and-named", "Find the definition of Bootstrapper::setup.",
             "ambiguous", ((direct, "Bootstrapper"), (namespaced, r"Deploy\Bootstrapper")),
             ((direct, "local-global"), (namespaced, "shared-deploy"))),
    )

    repo = "parcel"
    base, child = "src/BasePolicy.php", "src/ParcelPolicy.php"
    sources = {
        base: """<?php
namespace Shipping;
class BasePolicy {
    public function checkState() {
        return 'parent-state';
    }
}
""",
        child: """<?php
namespace Shipping;
use Shipping\\BasePolicy as PolicyAlias;

class ParcelPolicy extends PolicyAlias {
    public function status() {
        return 'parcel-status';
    }
}
""",
    }
    yield repo, sources, (
        task(repo, sources, "explicit-parent", r"Find the definition of Shipping\BasePolicy::checkState.",
             "single_in_context", ((base, r"Shipping\BasePolicy"),), ((base, "parent-state"),)),
        task(repo, sources, "inherited", "Find the definition of ParcelPolicy::checkState.", "unresolved"),
        task(repo, sources, "aliased", "Find the definition of PolicyAlias::checkState.", "unresolved"),
        task(repo, sources, "direct-child", r"Find the definition of Shipping\ParcelPolicy::status.",
             "single_in_context", ((child, r"Shipping\ParcelPolicy"),), ((child, "parcel-status"),)),
    )

    repo = "framework"
    first, second = "lib/primary/Bus.php", "lib/shadow/Bus.php"
    sources = {
        first: "<?php\nnamespace Framework;\nclass Bus {\npublic function flush() {\nreturn 'primary';\n}\n}\n",
        second: "<?php\nnamespace Framework;\nclass Bus {\npublic function flush() {\nreturn 'shadow';\n}\n}\n",
        "lib/nested/Queue.php": "<?php\nnamespace Framework {\nclass Queue {\npublic function drain() {\nreturn 1;\n}\n}\n}\n",
    }
    yield repo, sources, (
        task(repo, sources, "duplicate-literal-owner", r"Find the definition of Framework\Bus::flush.",
             "ambiguous", ((first, r"Framework\Bus"), (second, r"Framework\Bus")),
             ((first, "primary"), (second, "shadow"))),
        task(repo, sources, "braced-namespace", r"Find the definition of Framework\Queue::drain.", "unresolved"),
    )
