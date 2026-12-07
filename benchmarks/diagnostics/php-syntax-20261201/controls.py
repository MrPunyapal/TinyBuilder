from pathlib import Path
from tempfile import TemporaryDirectory
import sys

from benchmarks.multi_region_measure import probe
from benchmarks.php_upstream_measure import ARMS

binaries = Path(sys.argv[1])
task = r"Find the definition of Lab\Worker::work."
integrated = "--integrated" in sys.argv
flags = (*ARMS["namespace"], "--byte-budget-php", "--php-retrieval-v2" if integrated else "--lex-php")
cases = [
    ("plain", "<?php", "", "", True),
    ("spaced_strict", "<?php declare ( strict_types = 1 ) ;", "", "", True),
    ("strict_ten", "<?php declare(strict_types=10);", "", "", False),
    ("strict_bad_identifier", "<?php declare(strict_ types=1);", "", "", False),
    ("attribute", "<?php", "#[\\Lab\\Marker]\n", "", True),
    ("attribute_arguments", "<?php", "#[Marker('?>')]\n", "", False),
    ("attribute_close_tag", "<?php", "#[Marker]\n", "// ?> outside PHP", False),
    ("simple_interpolation", "<?php", "", '"{$word} ?>";', True),
    ("nested_interpolation", "<?php", "", '"{$array["?>"]}";', False),
    ("actual_exit", "<?php", "", "?>", False),
    ("comment_exit", "<?php", "", "# comment ?>", False),
]
with TemporaryDirectory(dir=binaries) as root:
    root = Path(root)
    for name, header, decoration, suffix, want in cases:
        source = (f"{header}\nnamespace Lab;\nclass Worker {{\n{decoration}"
                  "    public function work() {\n        return 1;\n    }\n}\n"
                  f"{suffix}\n")
        (root / "Worker.php").write_text(source,encoding="utf-8")
        samples = probe(binaries / ("integrated.exe" if integrated else "header-attribute-interpolation.exe"), root, task, flags)
        assert all((s["php_resolution"]["status"] == "single_in_context") == want for s in samples), name
        print(name, "pass")
