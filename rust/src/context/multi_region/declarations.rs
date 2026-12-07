/// Accept only a direct request for two definitions of a single identifier.
pub(super) fn requested_symbol(task: &str) -> Option<&str> {
    let mut parts = task.split_ascii_whitespace();
    let [verb, count, noun, of, name] = std::array::from_fn(|_| parts.next());
    if parts.next().is_some()
        || !matches!(
            verb?.to_ascii_lowercase().as_str(),
            "find" | "show" | "locate"
        )
        || !matches!(count?.to_ascii_lowercase().as_str(), "both" | "two")
        || !matches!(
            noun?.to_ascii_lowercase().as_str(),
            "definitions" | "declarations"
        )
        || !of?.eq_ignore_ascii_case("of")
    {
        return None;
    }
    let name = name?.trim_end_matches(['.', '?']);
    let name = if let Some(quoted) = name.strip_prefix('`') {
        quoted.strip_suffix('`')?
    } else {
        name
    };
    let mut bytes = name.bytes();
    (name.len() <= 80
        && bytes
            .next()
            .is_some_and(|ch| ch.is_ascii_alphabetic() || ch == b'_')
        && bytes.all(|ch| ch.is_ascii_alphanumeric() || ch == b'_'))
    .then_some(name)
}

/// Find two exact names with a one-line PHP signature and a body opener.
/// Unhandled PHP source forms fall back to lexical retrieval.
pub(super) fn php_pair(source: &str, symbol: &str) -> Option<[usize; 2]> {
    if source.lines().next()?.trim() != "<?php" || source.contains("?>") || source.contains("<<<") {
        return None;
    }
    let mut mode = Mode::Code;
    let mut found = [0; 2];
    let mut count = 0;
    let mut lines = source.lines().enumerate().skip(1).peekable();
    while let Some((line_number, line)) = lines.next() {
        let is_header = mode == Mode::Code && named_header(line, symbol);
        let (next_mode, closing_paren, last_code) =
            scan_line(line.as_bytes(), mode, is_header, |_| {});
        if is_header {
            let opens_body = last_code == Some(b'{')
                || (last_code != Some(b';')
                    && next_mode == Mode::Code
                    && lines.peek().is_some_and(|(_, next)| next.trim() == "{"));
            if count == found.len() || !closing_paren || !opens_body {
                return None;
            }
            found[count] = line_number;
            count += 1;
        }
        mode = next_mode;
    }
    (count == found.len() && mode == Mode::Code).then_some(found)
}

fn named_header(line: &str, symbol: &str) -> bool {
    method_name(line) == Some(symbol)
}

pub(super) fn method_name(line: &str) -> Option<&str> {
    let mut rest = line.trim_start();
    while let Some((word, trailing)) = rest.split_once(char::is_whitespace) {
        rest = trailing.trim_start();
        match word {
            "public" | "protected" | "private" | "static" | "final" | "abstract" => {}
            "function" => {
                let rest = rest.strip_prefix('&').unwrap_or(rest).trim_start();
                return Some(rest.split_once('(')?.0.trim_end());
            }
            _ => return None,
        }
    }
    None
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Mode {
    Code,
    Comment,
    Quoted(u8),
}

pub(super) fn scan_line(
    line: &[u8],
    mode: Mode,
    is_header: bool,
    code: impl FnMut(u8),
) -> (Mode, bool, Option<u8>) {
    scan_line_inner::<false, false>(line, mode, is_header, code).expect("unchecked scan")
}

pub(super) fn scan_guarded_line<const EXTENDED: bool>(
    line: &[u8],
    mode: Mode,
    is_header: bool,
    code: impl FnMut(u8),
) -> Option<(Mode, bool, Option<u8>)> {
    scan_line_inner::<true, EXTENDED>(line, mode, is_header, code)
}

fn scan_line_inner<const CHECK_PHP_MODE: bool, const EXTENDED: bool>(
    line: &[u8],
    mut mode: Mode,
    is_header: bool,
    mut code: impl FnMut(u8),
) -> Option<(Mode, bool, Option<u8>)> {
    let mut i = 0;
    let mut closing_paren = false;
    let mut last_code = None;
    while i < line.len() {
        match (mode, line[i], line.get(i + 1)) {
            (Mode::Code, b'/', Some(b'*')) => {
                mode = Mode::Comment;
                i += 1;
            }
            (Mode::Comment, b'*', Some(b'/')) => {
                mode = Mode::Code;
                i += 1;
            }
            (Mode::Code, b'?', Some(b'>')) if CHECK_PHP_MODE => return None,
            (Mode::Code, b'#', Some(b'[')) if CHECK_PHP_MODE => return None,
            (Mode::Code, b'_', Some(b'_'))
                if CHECK_PHP_MODE
                    && line[i..]
                        .get(..15)
                        .is_some_and(|prefix| prefix.eq_ignore_ascii_case(b"__halt_compiler")) =>
            {
                return None;
            }
            (Mode::Code, b'/', Some(b'/')) | (Mode::Code, b'#', _) => {
                if CHECK_PHP_MODE && line[i..].windows(2).any(|bytes| bytes == b"?>") {
                    return None;
                }
                break;
            }
            // Complex interpolation introduces PHP syntax inside a literal.
            (Mode::Quoted(b'"' | 96), b'{', Some(b'$')) if CHECK_PHP_MODE => {
                if !EXTENDED {
                    return None;
                }
                let mut name = line[i + 2..].iter();
                if !name
                    .next()
                    .is_some_and(|b| b.is_ascii_alphabetic() || *b == b'_')
                {
                    return None;
                }
                let length = name
                    .take_while(|b| b.is_ascii_alphanumeric() || **b == b'_')
                    .count()
                    + 1;
                if line.get(i + 2 + length) != Some(&b'}') {
                    return None;
                }
                i += length + 2;
            }
            (Mode::Quoted(b'"' | 96), b'$', Some(b'{')) if CHECK_PHP_MODE => return None,
            (Mode::Quoted(b'"' | 96), b'\\', Some(b'{'))
                if CHECK_PHP_MODE && line.get(i + 2) == Some(&b'$') =>
            {
                return None
            }
            (Mode::Code, mark @ (b'\'' | b'"' | 96), _) => mode = Mode::Quoted(mark),
            (Mode::Quoted(_), b'\\', _) => i += 1,
            (Mode::Quoted(mark), ch, _) if mark == ch => mode = Mode::Code,
            (Mode::Code, ch, _) => {
                code(ch);
                if is_header && !ch.is_ascii_whitespace() {
                    closing_paren |= ch == b')';
                    last_code = Some(ch);
                }
            }
            _ => {}
        }
        i += 1;
    }
    Some((mode, closing_paren, last_code))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requires_an_explicit_pair_of_one_named_symbol() {
        assert_eq!(
            requested_symbol("Show two declarations of `print_label`."),
            Some("print_label")
        );
        for query in [
            "Find a definition of print_label.",
            "Find both uses of print_label.",
            "Find both definitions of print_label and summaries.",
            "Find both definitions of ../sample.php.",
            "Find both definitions of Courier::print_label.",
        ] {
            assert_eq!(requested_symbol(query), None);
        }
    }

    #[test]
    fn counts_declarations_and_ignores_identical_text_inside_literals_and_comments() {
        let text = "<?php\nclass A {\n public function send() {\n }\n}\n/*\nfunction send() {\n*/\n"
            .to_owned()
            + "$sample = \"foo\nfunction send() {\n\";\n$obj->send();\n"
            + "class B {\n public function send() {\n }\n}\nfunction sendable() {\n}\n";
        assert_eq!(php_pair(&text, "send"), Some([2, 13]));
        assert_eq!(
            php_pair(&(text.clone() + "function send() {\n}\n"), "send"),
            None
        );
        assert_eq!(php_pair(&(text + "$s = <<<TEXT\nTEXT;\n"), "send"), None);
        assert_eq!(
            php_pair(
                "<?php\nfunction send()\n{\n}\nfunction send() {\n}\n",
                "send"
            ),
            Some([1, 4])
        );
        assert_eq!(
            php_pair(
                "<?php\nfunction send() {\n}\npublic function send(); // {\n",
                "send"
            ),
            None
        );
        assert_eq!(
            php_pair(
                "<?php\nfunction send(\n    $payload\n) {\n}\nfunction send() {\n}\n",
                "send"
            ),
            None
        );
    }
}
