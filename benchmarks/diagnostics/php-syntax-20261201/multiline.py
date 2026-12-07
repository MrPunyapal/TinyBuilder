from pathlib import Path

path = Path("rust/src/context/multi_region/structural.rs")
s = path.read_text(encoding="utf-8")
needle = "fn class_name(line"
assert s.count(needle) == 1
s = s.replace(needle, """// Support a narrow multiline signature without looking past malformed syntax.
fn multiline_type(text: &str) -> bool {
    let text = text.strip_prefix('?').unwrap_or(text);
    text.strip_prefix('\\\\').unwrap_or(text).split('\\\\').all(identifier)
}

fn multiline_parameter(line: &str) -> bool {
    let Some(parameter) = line.strip_suffix(',') else { return false; };
    let (parameter, default) = parameter.split_once('=').map_or((parameter, None), |(param, val)| (param, Some(val.trim())));
    if default.is_some_and(|val| val != "null") { return false; }
    let mut parts = parameter.split_ascii_whitespace();
    match (parts.next(), parts.next(), parts.next()) {
        (Some(ty), Some(name), None) => multiline_type(ty)
            && name.strip_prefix('$').is_some_and(identifier),
        _ => false,
    }
}

fn multiline_body_opener(line: &str) -> bool {
    let Some(tail) = line.strip_prefix(')').and_then(|line| line.strip_suffix('{')) else { return false; };
    let tail = tail.trim();
    tail.is_empty() || tail.strip_prefix(':').is_some_and(|ty| multiline_type(ty.trim()))
}

fn class_name(line""")
needle = "        let before = depth;"
assert s.count(needle) >= 1
s = s.replace(needle, """        if check_php_mode && header && line.trim_end().ends_with('(') {
            if opening.is_some() || found.is_some() || line.len() > 256 { return None; }
            let mut closed = false;
            for (_, continuation) in lines.by_ref().take(12) {
                if continuation.len() > 128 { return None; }
                let continuation = continuation.trim();
                if multiline_body_opener(continuation) {
                    closed = true;
                    break;
                }
                if !multiline_parameter(continuation) { return None; }
            }
            if !closed { return None; }
            opening = Some(index);
            entered = true;
            depth += 1;
            continue;
        }
        let before = depth;""", 1)
path.write_text(s, encoding="utf-8")
