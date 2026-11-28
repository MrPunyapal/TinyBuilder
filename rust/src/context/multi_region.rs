//! Lab-only read evidence. Split regions are never exposed as an edit snapshot.
use super::{normalized_words, retrieve_lab_aligned, visit_identifier_terms, Context, FILE_BYTES};
use crate::project::Project;
use anyhow::Result;
use std::collections::BTreeMap;

mod declarations;

const MAX_CANDIDATES: usize = 64;
const NEARBY_LINES: usize = 4;

#[derive(Debug)]
pub struct LabRegion {
    pub first_line: usize,
    pub last_line: usize,
    pub start_byte: usize,
    pub end_byte: usize,
    pub text: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Window {
    start: usize,
    end: usize,
    terms: u32,
}

pub fn retrieve_lab_regions(
    project: &Project, task: &str, limit: usize,
) -> Result<(Context, Vec<Option<Vec<LabRegion>>>)> {
    retrieve_regions(project, task, limit, None)
}

/// Lab-only opt-in for explicit requests for two PHP declarations.
pub fn retrieve_lab_declarations(
    project: &Project, task: &str, limit: usize,
) -> Result<(Context, Vec<Option<Vec<LabRegion>>>)> {
    retrieve_regions(project, task, limit, declarations::requested_symbol(task))
}

fn retrieve_regions(
    project: &Project, task: &str, limit: usize, symbol: Option<&str>,
) -> Result<(Context, Vec<Option<Vec<LabRegion>>>)> {
    anyhow::ensure!((1..=3).contains(&limit), "Invalid lab region limit");
    let baseline = retrieve_lab_aligned(project, task, false)?;
    let words = normalized_words(task);
    let masks: BTreeMap<_, _> = words.iter().enumerate().map(|(i,w)| (w.as_str(), 1u32 << i)).collect();
    let mut replacements = Vec::with_capacity(baseline.files.len());
    for (file, &(first, last)) in baseline.files.iter().zip(&baseline.ranges) {
        // A one-region diagnostic uses the same candidate pipeline and
        // falls back, because approving a split requires two regions.
        let regions = if file.truncated {
            // A file prefix may end on a chopped line. Keep the established
            // contiguous snapshot instead of reporting new partial ranges.
            project.excerpt_source(&file.path).ok()
                .filter(|(_, _, scan_truncated)| !scan_truncated)
                .and_then(|(_, source, _)| {
                    let pair = symbol.filter(|_| limit >= 2 && file.path.ends_with(".php"))
                        .and_then(|symbol| declarations::php_pair(&source, symbol));
                    select_regions(&source, &file.text, (first, last), &masks, limit, pair)
                })
        } else { None };
        replacements.push(regions);
    }
    Ok((baseline, replacements))
}

pub(super) fn region_label(first: usize, last: usize) -> String {
    format!("\n[lines {first}–{last}]\n")
}

pub fn region_overhead(first: usize, last: usize, after_gap: bool) -> usize {
    region_label(first, last).len() + if after_gap { "\n[…omitted…]\n".len() } else { 0 }
}

fn term_mask(line: &str, words: &BTreeMap<&str, u32>) -> u32 {
    let mut mask = 0;
    visit_identifier_terms(line, |term, _| mask |= words.get(term).copied().unwrap_or(0));
    mask
}

fn select_regions(
    source: &str, reference: &str, range: (usize, usize),
    words: &BTreeMap<&str, u32>, limit: usize, pair: Option<[usize; 2]>,
) -> Option<Vec<LabRegion>> {
    let (first, last) = range;
    let lines: Vec<_> = source.split_inclusive('\n').collect();
    let masks: Vec<_> = lines.iter().map(|line| term_mask(line, words)).collect();
    let mut offsets = vec![0];
    for line in &lines {
        offsets.push(offsets.last().unwrap() + line.len());
    }
    if source.get(*offsets.get(first.checked_sub(1)?)?..*offsets.get(last)?) != Some(reference) {
        return None;
    }
    let wanted = term_mask(reference, words);
    if let Some(anchors) = pair {
        if anchors.iter().any(|line| !(first..=last).contains(&(line + 1))) {
            let [left, right] = anchors.map(|line| {
                let start = line.saturating_sub(NEARBY_LINES);
                let end = (line + NEARBY_LINES + 1).min(lines.len());
                Window { start, end, terms: masks[start..end].iter().fold(0, |sum, value| sum | value) }
            });
            let size = offsets[left.end] - offsets[left.start] + region_overhead(left.start + 1, left.end, false)
                + offsets[right.end] - offsets[right.start] + region_overhead(right.start + 1, right.end, true);
            if left.end <= right.start && size <= FILE_BYTES && (left.terms | right.terms) & wanted == wanted {
                return Some(make_regions(source, &offsets, [left, right]));
            }
        }
    }
    let mut candidates = Vec::new();
    for (i, mask) in masks.iter().enumerate() {
        if *mask == 0 { continue; }
        let start = i.saturating_sub(NEARBY_LINES);
        let end = (i + NEARBY_LINES + 1).min(lines.len());
        if offsets[end] - offsets[start] + region_overhead(start + 1, end, true) > FILE_BYTES {
            continue;
        }
        let terms = masks[start..end].iter().fold(0, |sum, value| sum | value);
        let candidate = Window { start, end, terms };
        if candidates.last() != Some(&candidate) {
            candidates.push(candidate);
        }
    }
    candidates.sort_unstable_by_key(|w| (std::cmp::Reverse(w.terms.count_ones()), w.start, w.end));
    candidates.truncate(MAX_CANDIDATES);
    let mut selected: Vec<Window> = Vec::new();
    let mut covered = 0;
    let mut spent = 0;
    while selected.len() < limit {
        let fits = |w: &Window| {
            (w.terms & !covered) != 0
                && selected.iter().all(|s| w.end <= s.start || s.end <= w.start)
                && spent + offsets[w.end] - offsets[w.start]
                    + region_overhead(w.start + 1, w.end, !selected.is_empty()) <= FILE_BYTES
        };
        let Some(w) = candidates.iter().filter(|w| fits(w)).max_by_key(|w| (
            (w.terms & !covered).count_ones(), w.terms.count_ones(),
            std::cmp::Reverse(w.start), std::cmp::Reverse(w.end),
        )).copied() else { break };
        spent += offsets[w.end] - offsets[w.start] + region_overhead(w.start + 1, w.end, !selected.is_empty());
        covered |= w.terms;
        selected.push(w);
    }
    if selected.len() < 2 || covered & wanted != wanted || covered == wanted {
        return None;
    }
    selected.sort_unstable_by_key(|w| w.start);
    Some(make_regions(source, &offsets, selected))
}

fn make_regions(
    source: &str, offsets: &[usize], windows: impl IntoIterator<Item = Window>,
) -> Vec<LabRegion> {
    windows.into_iter().map(|w| LabRegion {
        first_line: w.start + 1, last_line: w.end,
        start_byte: offsets[w.start], end_byte: offsets[w.end],
        text: source[offsets[w.start]..offsets[w.end]].to_owned(),
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separates_distant_utf8_crlf_regions_without_claiming_completeness() {
        let body = format!("α turbine\r\n{}β voltage\r\n", "// gap\r\n".repeat(2600));
        let words = BTreeMap::from([("turbine", 1), ("voltage", 2)]);
        let regions = select_regions(&body, "α turbine\r\n", (1, 1), &words, 3, None).unwrap();
        assert_eq!(regions.len(), 2);
        assert!(regions[0].end_byte < regions[1].start_byte);
        for region in &regions {
            assert_eq!(&body[region.start_byte..region.end_byte], region.text);
        }
        assert!(select_regions(&body, "wrong snapshot", (1, 1), &words, 3, None).is_none());
        assert!(select_regions(&body, "α turbine\r\n", (1, 1), &words, 1, None).is_none());
    }

    #[test]
    fn repeated_terms_alone_do_not_displace_the_reference() {
        let body = format!("interlock\n{}interlock\n", "// gap\n".repeat(2600));
        let words = BTreeMap::from([("interlock", 1)]);
        assert!(select_regions(&body, "interlock\n", (1, 1), &words, 3, None).is_none());
    }
}
