//! Lab-only read evidence. Split regions are never exposed as an edit snapshot.
use super::{normalized_words, retrieve_lab_aligned, retrieve_lab_with_excerpt, term_mask, Context, LabRetrieval, FILE_BYTES};
use crate::project::{ContextExcerpt, Project};
use anyhow::Result;
use std::{borrow::Cow, collections::BTreeMap};

mod declarations;
mod structural;
mod namespace;
pub use namespace::{retrieve_lab_php_namespace, retrieve_lab_php_namespace_byte_budgeted, retrieve_lab_php_namespace_candidate, retrieve_lab_php_namespace_extended, retrieve_lab_php_namespace_ranked, NamespaceLookup, PhpOwnerCandidate};

const MAX_CANDIDATES: usize = 64;
const NEARBY_LINES: usize = 4;

#[derive(Debug, PartialEq, Eq)]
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
    retrieve_regions::<false>(project, task, limit, None, RegionSource::Reread, PhpWindows::default())
}

/// Lab-only opt-in for explicit requests for two PHP declarations.
pub fn retrieve_lab_declarations(
    project: &Project, task: &str, limit: usize,
) -> Result<(Context, Vec<Option<Vec<LabRegion>>>)> {
    retrieve_regions::<false>(project, task, limit, declarations::requested_symbol(task), RegionSource::Reread, PhpWindows::default())
}

/// Compare reuse of the validated excerpt source with the frozen reread path.
pub fn retrieve_lab_regions_reusing_source(
    project: &Project, task: &str, limit: usize, declaration_pairs: bool,
) -> Result<(Context, Vec<Option<Vec<LabRegion>>>)> {
    let symbol = declaration_pairs.then(|| declarations::requested_symbol(task)).flatten();
    retrieve_regions::<false>(project, task, limit, symbol, RegionSource::Reuse, PhpWindows::default())
}

/// Use the line masks already computed for the exact same aligned source.
pub fn retrieve_lab_regions_sharing_masks(
    project: &Project, task: &str, limit: usize, declaration_pairs: bool,
) -> Result<(Context, Vec<Option<Vec<LabRegion>>>)> {
    let symbol = declaration_pairs.then(|| declarations::requested_symbol(task)).flatten();
    retrieve_regions::<false>(project, task, limit, symbol, RegionSource::ShareMasks, PhpWindows::default())
}

/// Opt-ins for independently measuring scoped and right-edge evidence.
#[derive(Default)]
pub struct PhpWindows {
    pub scope: bool,
    pub complete_edge: bool,
}

pub fn retrieve_lab_php_windows(
    project: &Project, task: &str, limit: usize, declaration_pairs: bool, windows: PhpWindows,
) -> Result<(Context, Vec<Option<Vec<LabRegion>>>)> {
    retrieve_php_windows::<false>(project, task, limit, declaration_pairs, windows)
}

fn retrieve_php_windows<const OPTIMIZED: bool>(
    project: &Project, task: &str, limit: usize, declaration_pairs: bool, windows: PhpWindows,
) -> Result<(Context, Vec<Option<Vec<LabRegion>>>)> {
    let symbol = declaration_pairs.then(|| declarations::requested_symbol(task)).flatten();
    retrieve_regions::<OPTIMIZED>(project, task, limit, symbol, if OPTIMIZED { RegionSource::Optimized } else { RegionSource::Reuse }, windows)
}

#[derive(Default)]
struct RegionHints {
    pair: Option<[usize; 2]>,
    scoped: Option<(usize, usize)>,
    complete_edge: bool,
}

#[derive(PartialEq, Eq)]
enum RegionSource {
    Reread,
    Reuse,
    ShareMasks,
    Optimized,
}

fn retrieve_regions<const OPTIMIZED: bool>(
    project: &Project, task: &str, limit: usize, symbol: Option<&str>, mode: RegionSource, windows: PhpWindows,
) -> Result<(Context, Vec<Option<Vec<LabRegion>>>)> {
    anyhow::ensure!((1..=3).contains(&limit), "Invalid lab region limit");
    anyhow::ensure!(!task.trim().is_empty() && task.len() <= 8192, "Invalid task");
    let baseline = if mode == RegionSource::Reread {
        Some(retrieve_lab_aligned(project, task, false)?)
    } else {
        None
    };
    let words = normalized_words(task);
    let masks: BTreeMap<_, _> = words.iter().enumerate().map(|(i,w)| (w.as_str(), 1u32 << i)).collect();
    let subject = windows.scope.then(|| structural::qualified_subject(task)).flatten();
    let split = |source: &str, path: &str, text: &str, range, cached: Option<&[u32]>| {
        let hints = if path.ends_with(".php") {
            RegionHints {
                pair: symbol.filter(|_| limit >= 2).and_then(|symbol| declarations::php_pair(source, symbol)),
                scoped: subject.and_then(|(owner, method)| structural::scoped_method(source, owner, method)),
                complete_edge: windows.complete_edge,
            }
        } else {
            RegionHints::default()
        };
        select_regions(source, text, range, &masks, limit, hints, cached)
    };

    let Some(baseline) = baseline else {
        let mut replacements = Vec::new();
        let mut observe = |excerpt: &ContextExcerpt, source: Option<&str>, cached: Option<&[u32]>| {
            replacements.push(source.and_then(|source| split(
                source, &excerpt.read.path, &excerpt.read.text, (excerpt.first_line, excerpt.last_line), cached,
            )));
        };
        let context = retrieve_lab_with_excerpt::<OPTIMIZED>(
            project, task, LabRetrieval::Normalized, Some(false), Some((&mut observe, matches!(mode, RegionSource::ShareMasks | RegionSource::Optimized))), None,
        )?;
        return Ok((context, replacements));
    };
    let mut replacements = Vec::with_capacity(baseline.files.len());
    for (file, &(first, last)) in baseline.files.iter().zip(&baseline.ranges) {
        // A one-region diagnostic uses the same candidate pipeline and
        // falls back, because approving a split requires two regions.
        let regions = if file.truncated {
            // A file prefix may end on a chopped line. Keep the established
            // contiguous snapshot instead of reporting new partial ranges.
            project.excerpt_source(&file.path).ok()
                .filter(|(_, _, scan_truncated)| !scan_truncated)
                .and_then(|(_, source, _)| split(&source, &file.path, &file.text, (first, last), None))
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

fn select_regions(
    source: &str, reference: &str, range: (usize, usize),
    words: &BTreeMap<&str, u32>, limit: usize, hints: RegionHints,
    cached: Option<&[u32]>,
) -> Option<Vec<LabRegion>> {
    let (first, last) = range;
    let lines: Vec<_> = source.split_inclusive('\n').collect();
    let masks: Cow<'_, [u32]> = match cached {
        Some(masks) if masks.len() == lines.len() => Cow::Borrowed(masks),
        Some(_) => return None,
        None => Cow::Owned(lines.iter().map(|line| term_mask(line, words)).collect()),
    };
    let mut offsets = vec![0];
    for line in &lines {
        offsets.push(offsets.last().unwrap() + line.len());
    }
    if source.get(*offsets.get(first.checked_sub(1)?)?..*offsets.get(last)?) != Some(reference) {
        return None;
    }
    // Once exact full lines are verified, newlines separate terms identically.
    let wanted = if cached.is_some() {
        masks[first - 1..last].iter().fold(0, |sum, value| sum | value)
    } else {
        term_mask(reference, words)
    };
    let finish = |mut selected: Vec<Window>| {
        if hints.complete_edge {
            let mut bytes: usize = selected.iter().enumerate().map(|(i, w)| {
                offsets[w.end] - offsets[w.start] + region_overhead(w.start + 1, w.end, i != 0)
            }).sum();
            for i in 0..selected.len() {
                let w = selected[i];
                if selected.get(i + 1).is_some_and(|next| next.start == w.end)
                    || !structural::closing_edge(source, &lines, w.start, w.end)
                {
                    continue;
                }
                let added = offsets[w.end + 1] - offsets[w.end]
                    + region_overhead(w.start + 1, w.end + 1, i != 0)
                    - region_overhead(w.start + 1, w.end, i != 0);
                if bytes + added <= FILE_BYTES {
                    selected[i].end += 1;
                    bytes += added;
                }
            }
        }
        make_regions(source, &offsets, selected)
    };
    if let Some((method_start, end)) = hints.scoped {
        let start = method_start.saturating_sub(NEARBY_LINES);
        if end - method_start <= 16 && (method_start < first - 1 || end > last)
            && offsets[end] - offsets[start] + region_overhead(start + 1, end, false) <= FILE_BYTES
        {
            let terms = masks[start..end].iter().fold(0, |sum, value| sum | value);
            if terms & wanted == wanted {
                return Some(finish(vec![Window { start, end, terms }]));
            }
        }
    }
    if let Some(anchors) = hints.pair {
        if anchors.iter().any(|line| !(first..=last).contains(&(line + 1))) {
            let [left, right] = anchors.map(|line| {
                let start = line.saturating_sub(NEARBY_LINES);
                let end = (line + NEARBY_LINES + 1).min(lines.len());
                Window { start, end, terms: masks[start..end].iter().fold(0, |sum, value| sum | value) }
            });
            let size = offsets[left.end] - offsets[left.start] + region_overhead(left.start + 1, left.end, false)
                + offsets[right.end] - offsets[right.start] + region_overhead(right.start + 1, right.end, true);
            if left.end <= right.start && size <= FILE_BYTES && (left.terms | right.terms) & wanted == wanted {
                return Some(finish(vec![left, right]));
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
    Some(finish(selected))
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
        let regions = select_regions(&body, "α turbine\r\n", (1, 1), &words, 3, RegionHints::default(), None).unwrap();
        assert_eq!(regions.len(), 2);
        assert!(regions[0].end_byte < regions[1].start_byte);
        for region in &regions {
            assert_eq!(&body[region.start_byte..region.end_byte], region.text);
        }
        assert!(select_regions(&body, "wrong snapshot", (1, 1), &words, 3, RegionHints::default(), None).is_none());
        assert!(select_regions(&body, "α turbine\r\n", (1, 1), &words, 1, RegionHints::default(), None).is_none());
    }

    #[test]
    fn repeated_terms_alone_do_not_displace_the_reference() {
        let body = format!("interlock\n{}interlock\n", "// gap\n".repeat(2600));
        let words = BTreeMap::from([("interlock", 1)]);
        assert!(select_regions(&body, "interlock\n", (1, 1), &words, 3, RegionHints::default(), None).is_none());
    }

    #[test]
    fn reused_snapshot_keeps_short_and_scan_capped_files_out_of_region_selection() {
        let dir = tempfile::tempdir().unwrap();
        let pair = format!(
            "<?php\nclass A {{\npublic function openValve() {{\n}}\n}}\n{}class B {{\npublic function openValve() {{\n}}\n}}\n",
            "// archived status and routing record\n".repeat(500),
        );
        std::fs::write(dir.path().join("pair.php"), &pair).unwrap();
        std::fs::write(
            dir.path().join("capped.php"),
            format!("{pair}{}", "// padding\n".repeat(24_000)),
        ).unwrap();
        std::fs::write(dir.path().join("short.php"), "<?php\n// openValve\n").unwrap();
        let project = Project::new(dir.path()).unwrap();
        let task = "Find both definitions of openValve.";
        for share in [false, true] {
            let retrieve = if share { retrieve_lab_regions_sharing_masks } else { retrieve_lab_regions_reusing_source };
            let (context, replacements) = retrieve(&project, task, 3, true).unwrap();
            assert_eq!(context.files.len(), 3);
            assert_eq!(context.files.len(), replacements.len());
            for (file, regions) in context.files.iter().zip(replacements) {
                match file.path.as_str() {
                    "pair.php" => assert_eq!(regions.unwrap().len(), 2),
                    "capped.php" => assert!(file.truncated && regions.is_none()),
                    "short.php" => assert!(!file.truncated && regions.is_none()),
                    _ => panic!("Unexpected fixture file"),
                }
            }
        }
    }

    #[test]
    fn shared_masks_preserve_clipped_utf8_and_follow_fresh_queries_and_snapshots() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sensors.php");
        let source = format!(
            "<?php\r\n// {} heatValve\r\n{}// humidityPump",
            "α".repeat(8000),
            "// historical data\r\n".repeat(900),
        );
        std::fs::write(&path, &source).unwrap();
        let project = Project::new(dir.path()).unwrap();
        let collect = |query: &str| {
            let (reference, expected) = retrieve_lab_regions_reusing_source(&project, query, 3, false).unwrap();
            let (reused, actual) = retrieve_lab_regions_sharing_masks(&project, query, 3, false).unwrap();
            assert_eq!(reference.ranges, reused.ranges);
            assert_eq!(reference.incomplete, reused.incomplete);
            assert_eq!(expected, actual);
            assert_eq!(reference.files.len(), reused.files.len());
            for (before, after) in reference.files.iter().zip(&reused.files) {
                assert_eq!((&before.path, &before.text, before.truncated),
                           (&after.path, &after.text, after.truncated));
            }
            reused
        };
        let clipped = collect("Find heatValve.");
        assert_eq!(clipped.ranges, [(2, 2)]);
        assert!(clipped.files[0].text.contains("heatValve"));
        assert!(collect("Find humidityPump.").files[0].text.contains("humidityPump"));
        let rewritten = source.replace("heatValve", "flowValve");
        assert_eq!(rewritten.len(), source.len());
        std::fs::write(&path, rewritten).unwrap();
        let fresh = collect("Find flowValve.");
        assert!(fresh.files[0].text.contains("flowValve"));
        assert!(!fresh.files[0].text.contains("heatValve"));

        let many_terms = (0..40).map(|index| format!("term{index:02}")).collect::<Vec<_>>().join(" ");
        collect(&format!("Find humidityPump {many_terms}."));
        let absent = "Find missingSemaphore.";
        assert!(retrieve_lab_regions_reusing_source(&project, absent, 3, false).is_err());
        assert!(retrieve_lab_regions_sharing_masks(&project, absent, 3, false).is_err());
    }
}
