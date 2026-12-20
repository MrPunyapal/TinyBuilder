from pathlib import Path
import subprocess
import sys

var = sys.argv[1]
groups = set(var.split("-"))
structural=Path("rust/src/context/multi_region/structural.rs")
declarations=Path("rust/src/context/multi_region/declarations.rs")
def original(path):
    return subprocess.check_output(["git","show",f"HEAD:{path.as_posix()}"],encoding="utf-8")
s=original(structural)
d=original(declarations)
def swap(src, old, new):
    assert src.count(old)==1,old
    return src.replace(old,new)
if "header" in groups:
    s=swap(s,'matches!(\n            source.lines().next()?.trim(),\n            "<?php" | "<?php declare(strict_types=1);"\n        )',
           'php_header(source.lines().next()?)')
    s=swap(s,"fn class_name(line", """fn php_header(line: &str) -> bool {
    let Some(tail) = line.trim().strip_prefix("<?php") else { return false; };
    if tail.is_empty() { return true; }
    if !tail.starts_with([' ', '\\t']) { return false; }
    ["declare", "(", "strict_types", "=", "1", ")", ";"]
        .into_iter().try_fold(tail, |tail, token| tail.trim_start_matches([' ', '\\t']).strip_prefix(token))
        .is_some_and(str::is_empty)
}

fn class_name(line""")
if "attribute" in groups:
    s=swap(s,"        let class = depth == 0", """        // A standalone no-argument attribute cannot contain a brace or mode transition.
        if check_php_mode && mode == Mode::Code
            && line.trim().strip_prefix("#[").and_then(|part| part.strip_suffix(']'))
                .is_some_and(|name| name.trim().strip_prefix('\\\\').unwrap_or(name.trim()).split('\\\\').all(identifier))
        {
            continue;
        }
        let class = depth == 0""")
if "interpolation" in groups:
    old='''            (Mode::Quoted(b'"' | 96), b'{', Some(b'$'))
            | (Mode::Quoted(b'"' | 96), b'$', Some(b'{'))
                if CHECK_PHP_MODE =>
            {
                return None
            }'''
    new='''            (Mode::Quoted(b'"' | 96), b'{', Some(b'$')) if CHECK_PHP_MODE => {
                let mut name = line[i + 2..].iter();
                if !name.next().is_some_and(|b| b.is_ascii_alphabetic() || *b == b'_') {
                    return None;
                }
                let length = name.take_while(|b| b.is_ascii_alphanumeric() || **b == b'_').count() + 1;
                if line.get(i + 2 + length) != Some(&b'}') {
                    return None;
                }
                i += length + 2;
            }
            (Mode::Quoted(b'"' | 96), b'$', Some(b'{')) if CHECK_PHP_MODE => return None,'''
    d=swap(d,old,new)
structural.write_text(s,encoding="utf-8")
declarations.write_text(d,encoding="utf-8")
