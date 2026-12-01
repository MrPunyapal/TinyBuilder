from pathlib import Path
from tempfile import TemporaryDirectory
import sys
from benchmarks.multi_region_measure import probe
from benchmarks.php_upstream_measure import ARMS

scratch = Path(sys.argv[1])
task = r"Find the definition of Lab\Worker::work."
integrated = "--integrated" in sys.argv
flags = (*ARMS["namespace"], "--byte-budget-php", "--php-retrieval-v2" if integrated else "--lex-php")
valid = "    public function work(\n        int $value,\n        ?string $note = null,\n    ): string {\n        return 'ok';\n    }\n"
fixtures = [
    ("valid", valid, True),
    ("unfinished", valid.replace("    ): string {\n", ""), False),
    ("foreign_default", valid.replace(" = null", " = '?>'"), False),
    ("overlong", valid.replace("    ): string", ("        int $value,\n"*13)+"    ): string"), False),
    ("close_tag", valid.replace("        int $value,", "        int $value, // ?>"), False),
    ("abstract", valid.replace("): string {", "): string;"), False),
    ("comment", "/*\n"+valid+"*/\n", False),
    ("literal", "$x = 'literal\n"+valid.replace("'ok'", "null")+"';\n", False),
    ("duplicate", valid+valid, False),
]
with TemporaryDirectory(dir=scratch) as tmp:
    root = Path(tmp)
    for name, body, resolved in fixtures:
        (root/"Worker.php").write_bytes(("<?php\nnamespace Lab;\nclass Worker {\n"+body+"}\n").encode("utf-8"))
        samples = probe(scratch/ ("integrated.exe" if integrated else "multiline.exe"),root,task,flags)
        assert all((x["php_resolution"]["status"]=="single_in_context")==resolved for x in samples),name
        if resolved:
            assert all(x["files"][0]["regions"][0]["text"]==body for x in samples)
        print(name,"pass")
