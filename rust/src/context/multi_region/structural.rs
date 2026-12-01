use super::declarations::{method_name, scan_guarded_line, scan_line, Mode};

fn qualified_literal(task: &str) -> Option<&str> {
    let parts: Vec<_> = task.split_ascii_whitespace().collect();
    let (verb, noun, of, symbol) = match parts.as_slice() {
        [verb, "the", noun, of, symbol] | [verb, noun, of, symbol] => (*verb, *noun, *of, *symbol),
        _ => return None,
    };
    if !["find", "show", "locate"]
        .iter()
        .any(|v| verb.eq_ignore_ascii_case(v))
        || !noun.eq_ignore_ascii_case("definition")
        || !of.eq_ignore_ascii_case("of")
    {
        return None;
    }
    let symbol = symbol.trim_end_matches(['.', '?']).trim_matches('`');
    Some(symbol)
}

fn identifier(name: &str) -> bool {
    let mut bytes = name.bytes();
    name.len() <= 80
        && bytes
            .next()
            .is_some_and(|b| b.is_ascii_alphabetic() || b == b'_')
        && bytes.all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

/// A narrow single-subject query, expressed using two literal PHP identifiers.
pub(super) fn qualified_subject(task: &str) -> Option<(&str, &str)> {
    let (owner, method) = qualified_literal(task)?.split_once("::")?;
    (identifier(owner) && identifier(method)).then_some((owner, method))
}

pub(super) struct NamespaceSubject<'a> {
    pub namespace: Option<&'a str>,
    pub owner: &'a str,
    pub method: &'a str,
}

pub(super) fn namespace_subject(task: &str) -> Option<NamespaceSubject<'_>> {
    let (name, method) = qualified_literal(task)?.split_once("::")?;
    let path = name.strip_prefix('\\').unwrap_or(name);
    let (namespace, owner) = match path.rsplit_once('\\') {
        Some((prefix, owner)) if prefix.split('\\').all(identifier) => (Some(prefix), owner),
        Some(_) => return None,
        None => (name.starts_with('\\').then_some(""), path),
    };
    (identifier(owner) && identifier(method)).then_some(NamespaceSubject {
        namespace,
        owner,
        method,
    })
}

fn php_source(source: &str) -> bool {
    source
        .lines()
        .next()
        .is_some_and(|line| line.trim() == "<?php")
        && !source.contains("?>")
        && !source.contains("<<<")
}

fn php_header(line: &str) -> bool {
    let Some(tail) = line.trim().strip_prefix("<?php") else {
        return false;
    };
    if tail.is_empty() {
        return true;
    }
    if !tail.starts_with([' ', '\t']) {
        return false;
    }
    ["declare", "(", "strict_types", "=", "1", ")", ";"]
        .into_iter()
        .try_fold(tail, |tail, token| {
            tail.trim_start_matches([' ', '\t']).strip_prefix(token)
        })
        .is_some_and(str::is_empty)
}

// Accept a bounded set of multiline signatures without interpreting defaults.
fn multiline_type(text: &str) -> bool {
    let qualified = |name: &str| {
        let name = name.trim();
        name.strip_prefix('\\')
            .unwrap_or(name)
            .split('\\')
            .all(identifier)
    };
    match text.strip_prefix('?') {
        Some(nullable) => qualified(nullable),
        None => text.split('|').all(qualified),
    }
}

fn multiline_parameter(line: &str) -> Option<(&str, bool)> {
    let comma = line.ends_with(',');
    let parameter = line.strip_suffix(',').unwrap_or(line);
    let (declaration, default) = parameter
        .split_once('=')
        .map_or((parameter, None), |(param, val)| (param, Some(val.trim())));
    if default.is_some_and(|val| !matches!(val, "null" | "false" | "true" | "''" | "array()")) {
        return None;
    }
    let declaration = declaration.trim_end();
    let (ty, name) = declaration
        .rsplit_once(char::is_whitespace)
        .map_or(("", declaration), |(ty, name)| (ty.trim_end(), name));
    let identifier_name = name.strip_prefix('$').filter(|name| identifier(name))?;
    (ty.is_empty() || multiline_type(ty)).then_some((identifier_name, comma))
}

fn multiline_closing(line: &str) -> Option<bool> {
    let tail = line.strip_prefix(')')?;
    let brace_attached = tail.ends_with('{');
    let tail = tail.strip_suffix('{').unwrap_or(tail).trim();
    (tail.is_empty()
        || tail
            .strip_prefix(':')
            .is_some_and(|ty| multiline_type(ty.trim())))
    .then_some(brace_attached)
}

fn class_name(line: &str) -> Option<&str> {
    let mut words = line.split_ascii_whitespace();
    loop {
        match words.next()? {
            "final" | "abstract" | "readonly" => {}
            "class" => return Some(words.next()?.trim_end_matches('{')),
            _ => return None,
        }
    }
}

/// One zero-based, half-open method span under the unique root-level class.
/// Scope detection is deliberately limited to named PHP class bodies.
pub(super) fn scoped_method(source: &str, owner: &str, method: &str) -> Option<(usize, usize)> {
    locate_method::<false, false>(source, owner, method, false).map(|(_, span)| span)
}

#[cfg(test)]
pub(super) fn namespaced_method<'a>(
    source: &'a str,
    subject: &NamespaceSubject<'_>,
    check_php_mode: bool,
) -> Option<(&'a str, (usize, usize))> {
    namespaced_method_with_grammar::<false>(source, subject, check_php_mode)
}

pub(super) fn namespaced_method_with_grammar<'a, const EXTENDED: bool>(
    source: &'a str,
    subject: &NamespaceSubject<'_>,
    check_php_mode: bool,
) -> Option<(&'a str, (usize, usize))> {
    let (namespace, span) = if check_php_mode {
        locate_method::<true, EXTENDED>(source, subject.owner, subject.method, true)
    } else {
        locate_method::<false, false>(source, subject.owner, subject.method, true)
    }?;
    subject
        .namespace
        .is_none_or(|wanted| wanted == namespace)
        .then_some((namespace, span))
}

fn locate_method<'a, const CHECK_PHP_MODE: bool, const EXTENDED: bool>(
    source: &'a str,
    owner: &str,
    method: &str,
    namespace_aware: bool,
) -> Option<(&'a str, (usize, usize))> {
    let valid_source = if CHECK_PHP_MODE {
        let header = source.lines().next()?;
        let valid_header = if EXTENDED {
            php_header(header)
        } else {
            matches!(header.trim(), "<?php" | "<?php declare(strict_types=1);")
        };
        valid_header && !source.contains("<<<")
    } else {
        php_source(source)
    };
    if !valid_source {
        return None;
    }
    let mut lines = source.lines().enumerate().skip(1).peekable();
    let mut mode = Mode::Code;
    let mut depth = 0i32;
    let mut owns = false;
    let mut saw_owner = false;
    let mut opening = None;
    let mut entered = false;
    let mut found = None;
    let mut namespace = None;
    while let Some((index, line)) = lines.next() {
        if namespace_aware && depth == 0 && mode == Mode::Code {
            let trimmed = line.trim();
            if let Some(("namespace", rest)) = trimmed.split_once(char::is_whitespace) {
                let name = rest.trim().strip_suffix(';')?.trim();
                if !name.split('\\').all(identifier) || namespace.replace(name).is_some() {
                    return None;
                }
            }
        }
        // A standalone no-argument attribute cannot contain a brace or mode transition.
        if EXTENDED
            && mode == Mode::Code
            && line
                .trim()
                .strip_prefix("#[")
                .and_then(|part| part.strip_suffix(']'))
                .is_some_and(|name| {
                    name.trim()
                        .strip_prefix('\\')
                        .unwrap_or(name.trim())
                        .split('\\')
                        .all(identifier)
                })
        {
            continue;
        }
        let class = depth == 0 && mode == Mode::Code && class_name(line) == Some(owner);
        let header = owns && depth == 1 && mode == Mode::Code && method_name(line) == Some(method);
        if EXTENDED && header && line.trim_end().ends_with('(') {
            if opening.is_some() || found.is_some() || line.len() > 256 {
                return None;
            }
            let mut closing = None;
            let mut names = Vec::new();
            let mut can_add_parameter = true;
            for (_, continuation) in lines.by_ref().take(12) {
                if continuation.len() > 128 {
                    return None;
                }
                let continuation = continuation.trim();
                closing = multiline_closing(continuation);
                if closing.is_some() {
                    break;
                }
                let (name, comma) = multiline_parameter(continuation)?;
                if !can_add_parameter || names.contains(&name) {
                    return None;
                }
                names.push(name);
                can_add_parameter = comma;
            }
            if !closing? && lines.next_if(|(_, line)| line.trim() == "{").is_none() {
                return None;
            }
            opening = Some(index);
            entered = true;
            depth += 1;
            continue;
        }
        let before = depth;
        let mut minimum = depth;
        let update_depth = |ch| {
            match ch {
                b'{' => depth += 1,
                b'}' => depth -= 1,
                _ => {}
            }
            minimum = minimum.min(depth);
        };
        let (next, closes_signature, last) = if CHECK_PHP_MODE {
            scan_guarded_line::<EXTENDED>(line.as_bytes(), mode, class || header, update_depth)?
        } else {
            scan_line(line.as_bytes(), mode, class || header, update_depth)
        };
        if minimum < 0 {
            return None;
        }
        let body_opens = last == Some(b'{') && depth == before + 1
            || (last != Some(b';')
                && depth == before
                && next == Mode::Code
                && lines.peek().is_some_and(|(_, next)| next.trim() == "{"));
        if class {
            if saw_owner || !body_opens {
                return None;
            }
            saw_owner = true;
            owns = true;
        }
        if header {
            if opening.is_some() || found.is_some() || !body_opens || !closes_signature {
                return None;
            }
            opening = Some(index);
        }
        if let Some(start) = opening {
            if entered && minimum <= 1 && depth > 1 {
                return None;
            }
            entered |= depth >= 2;
            if entered && depth == 1 {
                found = Some((start, index + 1));
                opening = None;
                entered = false;
            }
        }
        if before > 0 && depth == 0 {
            owns = false;
        }
        mode = next;
    }
    (mode == Mode::Code && depth == 0 && opening.is_none())
        .then_some(found)
        .flatten()
        .map(|span| (namespace.unwrap_or(""), span))
}

/// Extend by one standalone brace only for a simple matched method tail.
pub(super) fn closing_edge(source: &str, lines: &[&str], start: usize, end: usize) -> bool {
    let Some(tail) = lines.get(end) else {
        return false;
    };
    let final_line = lines[end - 1].trim();
    if tail.trim() != "}" || !final_line.starts_with("return ") || !final_line.ends_with(';') {
        return false;
    }
    let Some(header) = (start..end)
        .rev()
        .find(|&i| method_name(lines[i]).is_some())
    else {
        return false;
    };
    let indent = |line: &str| line.len() - line.trim_start().len();
    if indent(lines[header]) != indent(tail) || !php_source(source) {
        return false;
    }
    let mut mode = Mode::Code;
    let mut depth = 0i32;
    for (i, line) in lines[..=end].iter().enumerate() {
        if (i == header || i == end - 1 || i == end) && mode != Mode::Code {
            return false;
        }
        let before = depth;
        let mut minimum = depth;
        let (next, signature_closed, last) = scan_line(line.as_bytes(), mode, i == header, |ch| {
            if i >= header {
                match ch {
                    b'{' => depth += 1,
                    b'}' => depth -= 1,
                    _ => {}
                }
                minimum = minimum.min(depth);
            }
        });
        if i == header {
            let opens_body = last == Some(b'{') && depth == 1
                || (last != Some(b';')
                    && depth == 0
                    && next == Mode::Code
                    && lines.get(i + 1).is_some_and(|line| line.trim() == "{"));
            if !signature_closed || !opens_body {
                return false;
            }
        }
        if i > header
            && i < end
            && (minimum < 0 || (before > 0 && minimum == 0) || (i == end - 1 && depth != 1))
        {
            return false;
        }
        mode = next;
    }
    mode == Mode::Code && depth == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn qualified_scope_ignores_comments_callers_and_rejects_duplicate_owners() {
        let source = "<?php\nclass Other {\npublic function target() {\nreturn 'other';\n}\n}\n/*\nclass Chosen {\nfunction target() {\n}\n}\n*/\nclass Chosen\n{\npublic function target(): string\n{\nreturn '}';\n}\n}\n";
        assert_eq!(
            qualified_subject("Find the definition of Chosen::target."),
            Some(("Chosen", "target"))
        );
        assert_eq!(
            qualified_subject("Find Chosen::target and Other::target."),
            None
        );
        assert_eq!(scoped_method(source, "Chosen", "target"), Some((14, 18)));
        assert_eq!(
            scoped_method(
                &format!("{source}class Chosen {{\n}}\n"),
                "Chosen",
                "target"
            ),
            None
        );
    }

    #[test]
    fn edge_requires_a_real_method_tail() {
        let source =
            "<?php\nclass A {\n    public function target() {\n        return '}';\n    }\n}\n";
        let lines: Vec<_> = source.split_inclusive('\n').collect();
        assert!(closing_edge(source, &lines, 1, 4));
        let fake = "<?php\n/*\n    public function target() {\n        return '}';\n    }\n*/\n";
        let lines: Vec<_> = fake.split_inclusive('\n').collect();
        assert!(!closing_edge(fake, &lines, 2, 4));
        let separate = "<?php\n    function target() {\n    }\n    if ($value) {\n        return $value;\n    }\n";
        let lines: Vec<_> = separate.split_inclusive('\n').collect();
        assert!(!closing_edge(separate, &lines, 1, 5));
    }

    #[test]
    fn guarded_namespace_distinguishes_tags_in_quotes_and_block_comments() {
        let subject = namespace_subject("Find the definition of Lab\\Worker::work.").unwrap();
        let source = r#"<?php declare(strict_types=1);
namespace Lab;
class Worker {
    public function work() {
        /* ?> */
        return "escaped \" ?>".' ?> ';
    }
}
"#;
        assert_eq!(namespaced_method(source, &subject, false), None);
        assert_eq!(
            namespaced_method(source, &subject, true),
            Some(("Lab", (3, 7)))
        );
        let multiline = source.replace("        /* ?> */", "        /*\n?>\n        */");
        assert_eq!(
            namespaced_method(&multiline, &subject, true),
            Some(("Lab", (3, 9)))
        );
    }

    #[test]
    fn guarded_namespace_falls_back_on_mode_exits_and_unsupported_tokens() {
        let subject = namespace_subject("Find the definition of Lab\\Worker::work.").unwrap();
        let source = "<?php\nnamespace Lab;\nclass Worker {\n    public function work() {\n        return 1;\n    }\n}\n";
        for suffix in [
            "?> Outside PHP",
            "// comment ?> Outside PHP",
            "# comment ?> Outside PHP",
            "__HALT_COMPILER();",
            "#[Attribute]",
            "$value = <<<TEXT\nTEXT;",
            r#"$value = "{$object->property}";"#,
            r#"$value = "\{$object->property}";"#,
        ] {
            let modified = format!("{source}{suffix}\n");
            assert_eq!(
                namespaced_method(&modified, &subject, true),
                None,
                "{suffix}"
            );
        }
        assert_eq!(
            namespaced_method(source, &subject, true),
            Some(("Lab", (3, 6)))
        );
    }

    #[test]
    fn extended_grammar_is_independent_and_preserves_method_boundaries() {
        let subject = namespace_subject("Find the definition of Lab\\Worker::work.").unwrap();
        let source = "<?php declare(strict_types = 1);\nnamespace Lab;\nclass Worker {\n    #[Marker]\n    public function work(\n        int $value,\n    ): string {\n        return \"{$value} ?>\";\n    }\n}\n";
        assert_eq!(namespaced_method(source, &subject, true), None);
        assert_eq!(
            namespaced_method_with_grammar::<true>(source, &subject, true),
            Some(("Lab", (4, 9)))
        );
        for suffix in [
            "// ?> outside PHP",
            "# ?> outside PHP",
            "$a = \"{$value->property}\";",
        ] {
            assert_eq!(
                namespaced_method_with_grammar::<true>(
                    &format!("{source}{suffix}\n"),
                    &subject,
                    true
                ),
                None
            );
        }
    }

    #[test]
    fn extended_multiline_accepts_untyped_defaults_and_unattached_union_body() {
        let subject = namespace_subject("Find the definition of Lab\\Worker::work.").unwrap();
        let start = "<?php\nnamespace Lab;\nclass Worker {\nfunction work(\n";
        let end = "    return true;\n}\n}\n";
        for signature in [
            "    $name,\n    $pattern = '',\n    $disabled = false,\n    $options = array(),\n    $ticket = null\n) {\n",
            "    int|string $width,\n    int | string $height,\n): array\n{\n",
        ] {
            let source = format!("{start}{signature}{end}");
            let span = namespaced_method_with_grammar::<true>(&source, &subject, true).unwrap().1;
            assert_eq!(span, (3, source.lines().count() - 1));
        }
        for signature in [
            "    $a\n    $b\n) {\n",
            "    $a,\n    $a,\n) {\n",
            "    $a = other(),\n) {\n",
            "    int| $a,\n) {\n",
            "    $a,\n): array\n// ?>\n{\n",
        ] {
            let source = format!("{start}{signature}{end}");
            assert_eq!(
                namespaced_method_with_grammar::<true>(&source, &subject, true),
                None
            );
        }
    }

    #[test]
    fn unsafe_owner_and_nested_block_use_the_existing_fallback() {
        let duplicate = "<?php\nnamespace A {\nclass Chosen {\nfunction send() {\n}\n}\n}\nnamespace B {\nclass Chosen {\nfunction send() {\n}\n}\n}\n";
        assert_eq!(scoped_method(duplicate, "Chosen", "send"), None);

        let nested = "<?php\nclass Chosen {\n    function send() {\n        if ($valid) {\n            return true;\n    }\n        return false;\n    }\n}\n";
        let lines: Vec<_> = nested.split_inclusive('\n').collect();
        assert!(!closing_edge(nested, &lines, 2, 5));
    }
}
