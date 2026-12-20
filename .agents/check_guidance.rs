//! Model-free validation for TinyBuilder's repository guidance.
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

const DOCS: [&str; 4] = [
    "AGENTS.md",
    "docs/AGENT_GUIDE.md",
    "docs/PROJECT_STATUS.md",
    "docs/CHATGPT_PROJECT_INSTRUCTIONS.md",
];
const REQUIRED: [&str; 7] = [
    "tinybuilder-onboard",
    "tinybuilder-maintainer",
    "tinybuilder-implementation",
    "tinybuilder-benchmark",
    "tinybuilder-model-research",
    "tinybuilder-release",
    "tinybuilder-knowledge-maintenance",
];
const SKILLS: &str = ".agents/skills";

fn read(root: &Path, label: &str, docs: &mut BTreeMap<String, String>, errors: &mut Vec<String>) {
    let content = root
        .join(label)
        .canonicalize()
        .ok()
        .filter(|path| path.starts_with(root) && path.is_file())
        .and_then(|path| fs::read_to_string(path).ok());
    match content {
        Some(content) => {
            if content.trim().is_empty() {
                errors.push(format!("{label}: empty guidance"));
            }
            docs.insert(label.to_owned(), content);
        }
        None => errors.push(format!("{label}: missing or unreadable guidance")),
    }
}

fn valid_name(name: &str) -> bool {
    name.len() <= 64
        && name.strip_prefix("tinybuilder-").is_some_and(|suffix| {
            suffix.split('-').all(|part| {
                !part.is_empty()
                    && part
                        .bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
            })
        })
}

fn valid_description(value: &str) -> bool {
    !value.is_empty()
        && value == value.trim()
        && value.chars().count() <= 1024
        && !value.contains(": ")
        && !value.contains(" #")
        && !value.starts_with(|c| "-?:,[]{}#&*!|>'\"%@".contains(c) || c == char::from(96))
        && !value.chars().any(|c| c < ' ')
}

// Only the repository's simple inline Markdown convention, not a general parser.
fn links(line: &str) -> impl Iterator<Item = (&str, &str)> {
    line.match_indices('[').filter_map(move |(offset, _)| {
        if line[..offset].ends_with('!') {
            return None;
        }
        let (label, rest) = line[offset + 1..].split_once(']')?;
        let (link, _) = rest.strip_prefix('(')?.split_once(')')?;
        (!label.is_empty() && !link.is_empty() && !link.chars().any(char::is_whitespace))
            .then_some((label, link))
    })
}

fn index_entry(line: &str) -> Option<(&str, &str)> {
    let (label, rest) = line.strip_prefix("- [")?.split_once(']')?;
    let (name, _) = rest
        .strip_prefix("(.agents/skills/")?
        .split_once("/SKILL.md):")?;
    (!label.is_empty() && !name.is_empty() && !name.contains('/')).then_some((label, name))
}

fn local_path(link: &str) -> Option<String> {
    if link.starts_with("//")
        || link.split_once(':').is_some_and(|(prefix, _)| {
            prefix
                .as_bytes()
                .first()
                .is_some_and(u8::is_ascii_alphabetic)
                && prefix
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"+.-".contains(&b))
        })
    {
        return None;
    }
    let path = link.split(['?', '#']).next().unwrap_or_default();
    if path.is_empty() {
        return None;
    }
    let buf = path.as_bytes();
    let mut bytes = Vec::with_capacity(buf.len());
    let mut i = 0;
    while i < buf.len() {
        if buf[i] == b'%' && i + 2 < buf.len() {
            let high = char::from(buf[i + 1]).to_digit(16);
            let low = char::from(buf[i + 2]).to_digit(16);
            if let (Some(high), Some(low)) = (high, low) {
                bytes.push((high * 16 + low) as u8);
                i += 3;
                continue;
            }
        }
        bytes.push(buf[i]);
        i += 1;
    }
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

fn validate(root: &Path) -> Vec<String> {
    let Ok(root) = root.canonicalize() else {
        return vec!["Could not resolve the repository root".into()];
    };
    let mut docs = BTreeMap::new();
    let mut errors = Vec::new();
    let mut names = BTreeSet::new();
    let mut declared_names = BTreeSet::new();
    for label in DOCS {
        read(&root, label, &mut docs, &mut errors);
    }
    let directory = root
        .join(SKILLS)
        .canonicalize()
        .ok()
        .filter(|path| path.starts_with(&root) && path.is_dir())
        .and_then(|path| fs::read_dir(path).ok());
    if let Some(entries) = directory {
        let mut paths = entries
            .filter_map(|entry| {
                entry
                    .map(|entry| entry.path())
                    .map_err(|_| {
                        errors.push(format!("{SKILLS}: unreadable skill directory entry"));
                    })
                    .ok()
            })
            .collect::<Vec<_>>();
        paths.sort();
        for path in paths {
            if !path.is_dir() {
                continue;
            }
            let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
                errors.push(format!("{SKILLS}: invalid skill directory name"));
                continue;
            };
            names.insert(name.to_owned());
            let label = format!("{SKILLS}/{name}/SKILL.md");
            read(&root, &label, &mut docs, &mut errors);
            let content = docs.get(&label).map_or("", String::as_str);
            let lines = content.lines().collect::<Vec<_>>();
            let metadata = match lines.as_slice() {
                ["---", name, description, "---", body @ ..] if !body.is_empty() => name
                    .strip_prefix("name: ")
                    .zip(description.strip_prefix("description: ")),
                _ => None,
            };
            let Some((declared, description)) = metadata else {
                errors.push(format!(
                    "{label}: expected name and description frontmatter"
                ));
                continue;
            };
            if declared != name || !valid_name(declared) {
                errors.push(format!("{label}: invalid name or directory mismatch"));
            }
            if !declared_names.insert(declared.to_owned()) {
                errors.push(format!("{label}: duplicate skill name"));
            }
            if !valid_description(description) {
                errors.push(format!("{label}: invalid single-line description"));
            }
            if !lines[4..].iter().any(|line| !line.trim().is_empty()) {
                errors.push(format!("{label}: missing skill instructions"));
            }
        }
    } else {
        errors.push(format!("{SKILLS}: missing or unreadable skill directory"));
    }
    let mut required = REQUIRED;
    required.sort();
    for name in required {
        if !names.contains(name) {
            errors.push(format!("{SKILLS}: required skill missing: {name}"));
        }
    }
    let mut indexed = BTreeSet::new();
    let mut duplicate = false;
    for (label, name) in docs
        .get("AGENTS.md")
        .into_iter()
        .flat_map(|s| s.lines())
        .filter_map(index_entry)
    {
        if label != name || !names.contains(name) {
            errors.push(format!("AGENTS.md: invalid skill index entry: {label}"));
        }
        duplicate |= !indexed.insert(name.to_owned());
    }
    if duplicate {
        errors.push("AGENTS.md: duplicate skill index entry".into());
    }
    for name in names.difference(&indexed) {
        errors.push(format!("AGENTS.md: skill not indexed: {name}"));
    }
    for (label, content) in docs {
        let document = root.join(&label);
        let parent = document.parent().expect("document is inside repository");
        let mut fenced = false;
        for line in content.lines() {
            let line_start = line.trim_start().as_bytes();
            if line_start.starts_with(b"~~~") || line_start.starts_with(&[96; 3]) {
                fenced = !fenced;
                continue;
            }
            if fenced {
                continue;
            }
            for (_, link) in links(line) {
                if let Some(path) = local_path(link) {
                    if !parent
                        .join(path)
                        .canonicalize()
                        .is_ok_and(|path| path.starts_with(&root))
                    {
                        errors.push(format!("{label}: invalid relative link: {link}"));
                    }
                }
            }
        }
    }
    errors
}

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    let Some(root) = args.next() else {
        eprintln!("Usage: check-guidance REPOSITORY_ROOT");
        return ExitCode::FAILURE;
    };
    if args.next().is_some() {
        eprintln!("Usage: check-guidance REPOSITORY_ROOT");
        return ExitCode::FAILURE;
    }
    let errors = validate(Path::new(&root));
    if errors.is_empty() {
        println!("Agent guidance metadata, index and relative links: pass");
        ExitCode::SUCCESS
    } else {
        for error in errors {
            eprintln!("{error}");
        }
        ExitCode::FAILURE
    }
}

#[cfg(test)]
#[path = "test_check_guidance.rs"]
mod tests;
