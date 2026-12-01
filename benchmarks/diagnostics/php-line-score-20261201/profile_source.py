from pathlib import Path
import sys

context=Path(sys.argv[1]).read_text(encoding="utf-8")

def extract(start, end):
    return context[context.index(start):context.index(end)]

header = """
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::hint::black_box;
use std::io::Read;
use std::time::Instant;
"""
harness = r"""
fn main() {
    let mut args = std::env::args().skip(1);
    let task = args.next().expect("task");
    let words = normalized_words(&task);
    let terms: BTreeMap<_, _> = words.iter().enumerate()
        .map(|(i, term)| (term.as_str(), 1u32 << i)).collect();
    let initials = identifier_initials(&terms);
    let mut sources = Vec::new();
    for path in args {
        let mut bytes = Vec::new();
        File::open(&path).unwrap().take(256 * 1024 + 1).read_to_end(&mut bytes).unwrap();
        if bytes.len() <= 12 * 1024 { continue; }
        let clipped = bytes.len() > 256 * 1024;
        bytes.truncate(256 * 1024);
        assert!(!bytes.contains(&0), "{path}");
        if let Err(error) = std::str::from_utf8(&bytes) {
            assert!(clipped && error.error_len().is_none(), "{path}");
            bytes.truncate(error.valid_up_to());
        }
        sources.push(String::from_utf8(bytes).unwrap());
    }
    let lines: Vec<_> = sources.iter().flat_map(|s| s.split_inclusive('\n')).collect();
    assert!(!lines.is_empty());
    for line in &lines {
        assert_eq!(term_mask(line, &terms), term_mask_with_initials(line, &terms, initials));
    }
    let boundary_cases = [
        "XMLChecks uses mixed_CASE and snake_cased fields",
        "☃RepositoryCategories billing categories 2FAEnabled\r\n",
        &format!("{} {} {}\n", "x".repeat(79), "Z".repeat(80), "Z".repeat(81)),
        "delivery_delivering status categories category",
    ];
    for line in boundary_cases {
        for raw in ["XML categories checks bill deliver", "2fa fields zzz", "xy", line] {
            let words = normalized_words(raw);
            let terms: BTreeMap<_, _> = words.iter().enumerate()
                .map(|(i, term)| (term.as_str(), 1u32 << i)).collect();
            assert_eq!(term_mask(line, &terms), term_mask_with_initials(line, &terms, identifier_initials(&terms)));
        }
    }
    println!("{} {}", lines.len(), sources.iter().map(String::len).sum::<usize>());
    for cycle in 0..21 {
        let mut samples = [0u128; 4];
        for i in 0..4 {
            let mode = (i + cycle) % 4;
            let start = Instant::now();
            match mode {
                0 => for _ in 0..8 { for line in &lines { black_box(line); } },
                1 => for _ in 0..8 { for line in &lines {
                    visit_identifier_terms(black_box(line), |term, _| { black_box(term); });
                } },
                2 => for _ in 0..8 { for line in &lines {
                    black_box(term_mask(black_box(line), black_box(&terms)));
                } },
                _ => for _ in 0..8 { for line in &lines {
                    black_box(term_mask_with_initials(black_box(line), black_box(&terms), black_box(initials)));
                } },
            }
            samples[mode] = start.elapsed().as_nanos() / 8;
        }
        if cycle >= 4 {
            println!("{} {} {} {}", samples[0], samples[1], samples[2], samples[3]);
        }
    }
}
"""
selected = [
    extract("const STOP:", "fn terms("),
    extract("fn term_mask(", "fn retrieve_lab_with_excerpt("),
    extract("fn normalized_words(", "fn is_line_comment("),
    extract("fn identifier_terms(", "fn expand_dependencies("),
]
Path(sys.argv[2]).write_text(header + "\n".join(selected) + harness, encoding="utf-8")
