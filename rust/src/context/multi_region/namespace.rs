use super::{
    region_overhead, retrieve_php_windows, retrieve_lab_with_excerpt,
    structural::{namespace_subject, namespaced_method_with_grammar},
    Context, LabRegion, LabRetrieval, PhpWindows, FILE_BYTES,
};
use crate::project::{ContextExcerpt, Project, RankBonus};
use anyhow::{ensure, Result};

#[derive(Debug)]
pub struct PhpOwnerCandidate {
    pub path: String,
    pub owner: String,
    pub method: String,
    pub evidence_included: bool,
}

pub struct NamespaceLookup {
    pub context: Context,
    pub regions: Vec<Option<Vec<LabRegion>>>,
    /// None means the request was outside the experimental grammar.
    pub candidates: Option<Vec<PhpOwnerCandidate>>,
}

/// Resolve named methods among the existing checked PHP snapshots.
pub fn retrieve_lab_php_namespace(
    project: &Project,
    task: &str,
    limit: usize,
    declaration_pairs: bool,
    complete_edge: bool,
) -> Result<NamespaceLookup> {
    retrieve_namespace::<false>(
        project,
        task,
        limit,
        declaration_pairs,
        complete_edge,
        false,
        Some(16),
        false,
    )
}

/// Apply the lab ranking bonus only to literal namespace-qualified requests.
pub fn retrieve_lab_php_namespace_ranked(
    project: &Project,
    task: &str,
    limit: usize,
    declaration_pairs: bool,
    complete_edge: bool,
) -> Result<NamespaceLookup> {
    retrieve_namespace::<false>(
        project,
        task,
        limit,
        declaration_pairs,
        complete_edge,
        true,
        Some(16),
        false,
    )
}

/// Deliver a complete verified method when it fits the existing file-byte budget.
pub fn retrieve_lab_php_namespace_byte_budgeted(
    project: &Project,
    task: &str,
    limit: usize,
    declaration_pairs: bool,
    complete_edge: bool,
) -> Result<NamespaceLookup> {
    retrieve_namespace::<false>(
        project,
        task,
        limit,
        declaration_pairs,
        complete_edge,
        false,
        None,
        false,
    )
}

/// Compare guarded PHP mode scanning and owner ranking under the byte budget.
pub fn retrieve_lab_php_namespace_candidate(
    project: &Project,
    task: &str,
    limit: usize,
    declaration_pairs: bool,
    complete_edge: bool,
    check_php_mode: bool,
    boost_exact_owner: bool,
) -> Result<NamespaceLookup> {
    retrieve_namespace::<false>(
        project, task, limit, declaration_pairs, complete_edge, boost_exact_owner, None,
        check_php_mode,
    )
}

/// Retrieve through the independently measured experimental PHP path.
pub fn retrieve_lab_php_namespace_extended(
    project: &Project,
    task: &str,
    limit: usize,
    declaration_pairs: bool,
    complete_edge: bool,
) -> Result<NamespaceLookup> {
    retrieve_namespace::<true>(project, task, limit, declaration_pairs, complete_edge, false, None, true)
}

fn retrieve_namespace<const EXTENDED: bool>(
    project: &Project,
    task: &str,
    limit: usize,
    declaration_pairs: bool,
    complete_edge: bool,
    boost_exact_owner: bool,
    method_line_limit: Option<usize>,
    check_php_mode: bool,
) -> Result<NamespaceLookup> {
    ensure!((1..=3).contains(&limit), "Invalid lab region limit");
    let Some(subject) = namespace_subject(task) else {
        let (context, regions) = retrieve_php_windows::<EXTENDED>(
            project,
            task,
            limit,
            declaration_pairs,
            PhpWindows {
                scope: true,
                complete_edge,
            },
        )?;
        return Ok(NamespaceLookup {
            context,
            regions,
            candidates: None,
        });
    };

    // Exact resolution cannot succeed when the checked snapshot lacks
    // any of the literal identifier components.
    let mentions_subject = |source: &str| {
        source.contains(subject.owner)
            && source.contains(subject.method)
            && subject.namespace.is_none_or(|namespace| source.contains(namespace))
    };
    let mut locations = Vec::new();
    let mut observe = |excerpt: &ContextExcerpt, source: Option<&str>, _: Option<&[u32]>| {
        let candidate = (|| {
            if !excerpt.read.path.ends_with(".php") {
                return None;
            }
            let source = source
                .or_else(|| (!excerpt.read.truncated).then_some(excerpt.read.text.as_str()))?;
            if EXTENDED && !mentions_subject(source) {
                return None;
            }
            let (namespace, (start, end)) =
                namespaced_method_with_grammar::<EXTENDED>(source, &subject, check_php_mode)?;
            let region = method_region(source, start, end, method_line_limit);
            let owner = if namespace.is_empty() {
                subject.owner.to_owned()
            } else {
                format!("{namespace}\\{}", subject.owner)
            };
            Some((
                PhpOwnerCandidate {
                    path: excerpt.read.path.clone(),
                    owner,
                    method: subject.method.to_owned(),
                    evidence_included: region.is_some(),
                },
                region,
            ))
        })();
        locations.push(candidate);
    };

    // The maximum lexical score is 582. A verified direct owner ranks above it.
    let exact_bonus = |path: &str, source: &str| {
        if path.ends_with(".php")
            && source.contains(subject.owner)
            && source.contains(subject.method)
            && subject
                .namespace
                .is_some_and(|namespace| source.contains(namespace))
            && namespaced_method_with_grammar::<EXTENDED>(source, &subject, check_php_mode).is_some()
        {
            1000
        } else {
            0
        }
    };
    let rank_bonus: Option<&RankBonus<'_>> =
        (boost_exact_owner && subject.namespace.is_some()).then_some(&exact_bonus);
    let context = retrieve_lab_with_excerpt::<EXTENDED>(
        project,
        task,
        LabRetrieval::Normalized,
        Some(false),
        Some((&mut observe, false)),
        rank_bonus,
    )?;
    let mut candidates = Vec::new();
    let mut ranges = Vec::new();
    let mut regions = Vec::new();
    for (range, location) in context.ranges.iter().zip(locations) {
        if let Some((candidate, region)) = location {
            candidates.push(candidate);
            if let Some(region) = region {
                ranges.push(*range);
                regions.push(Some(vec![region]));
            }
        }
    }
    if candidates.is_empty() {
        return Ok(NamespaceLookup {
            regions: (0..context.files.len()).map(|_| None).collect(),
            context,
            candidates: Some(candidates),
        });
    }
    let mut context = context;
    // Path membership is bounded by the four already-checked excerpts.
    context.files.retain(|file| {
        candidates
            .iter()
            .any(|candidate| candidate.evidence_included && candidate.path == file.path)
    });
    context.ranges = ranges;
    context.incomplete = true;
    Ok(NamespaceLookup {
        context,
        regions,
        candidates: Some(candidates),
    })
}

fn method_region(
    source: &str,
    start: usize,
    end: usize,
    line_limit: Option<usize>,
) -> Option<LabRegion> {
    if line_limit.is_some_and(|limit| end - start > limit) {
        return None;
    }
    let mut lines = source.split_inclusive('\n');
    let start_byte = lines.by_ref().take(start).map(str::len).sum::<usize>();
    let size = lines.take(end - start).map(str::len).sum::<usize>();
    if size == 0 || size + region_overhead(start + 1, end, false) > FILE_BYTES {
        return None;
    }
    Some(LabRegion {
        first_line: start + 1,
        last_line: end,
        start_byte,
        end_byte: start_byte + size,
        text: source[start_byte..start_byte + size].to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::multi_region::structural::namespaced_method;

    #[test]
    fn owner_candidates_remain_bounded_to_checked_files() {
        let home = tempfile::tempdir().unwrap();
        for index in 0..5 {
            let source = format!(
                "<?php\nnamespace Group{index};\nclass Worker {{\n    public function dispatch() {{\n        return {index};\n    }}\n}}\n"
            );
            std::fs::write(home.path().join(format!("group{index}.php")), source).unwrap();
        }
        std::fs::write(home.path().join(".env"), "<?php\nclass Worker {}\n").unwrap();
        let project = Project::new(home.path()).unwrap();
        let lookup = retrieve_lab_php_namespace(
            &project,
            "Find the definition of Worker::dispatch.",
            3,
            true,
            true,
        )
        .unwrap();
        let candidates = lookup.candidates.unwrap();
        assert_eq!(candidates.len(), 4);
        assert_eq!(lookup.context.files.len(), 4);
        assert_eq!(lookup.regions.len(), 4);
        assert!(lookup.context.incomplete);
        for (candidate, file) in candidates.iter().zip(lookup.context.files) {
            assert_eq!(candidate.path, file.path);
            assert_ne!(candidate.path, ".env");
        }
    }

    #[test]
    fn candidates_outside_context_do_not_turn_local_uniqueness_into_global_proof() {
        let home = tempfile::tempdir().unwrap();
        let source = "<?php\nnamespace App;\nclass Worker {\n    public function dispatch() {\n        return 1;\n    }\n}\n";
        std::fs::write(home.path().join("Worker.php"), source).unwrap();
        std::fs::write(home.path().join("Hidden.php"), source).unwrap();
        for suffix in ["Alpha", "Beta", "Gamma"] {
            let decoy = "<?php\n// App worker dispatch definition archived listing\n";
            std::fs::write(
                home.path().join(format!("WorkerDispatch{suffix}.php")),
                decoy,
            )
            .unwrap();
        }
        let project = Project::new(home.path()).unwrap();
        let lookup = retrieve_lab_php_namespace(
            &project,
            "Find the definition of App\\Worker::dispatch.",
            3,
            true,
            true,
        )
        .unwrap();
        let candidates = lookup.candidates.unwrap();
        assert_eq!(candidates.len(), 1);
        assert_eq!(candidates[0].path, "Worker.php");
        assert!(lookup.context.incomplete);
    }

    #[test]
    fn detected_candidate_remains_ambiguous_when_its_evidence_exceeds_limit() {
        let home = tempfile::tempdir().unwrap();
        for (filename, padding) in [("short.php", 0), ("long.php", 20)] {
            let source = format!(
                "<?php\nnamespace App;\nclass Worker {{\n    public function dispatch() {{\n{}        return 1;\n    }}\n}}\n",
                "        // additional source line\n".repeat(padding),
            );
            std::fs::write(home.path().join(filename), source).unwrap();
        }
        let project = Project::new(home.path()).unwrap();
        let lookup = retrieve_lab_php_namespace(
            &project,
            "Find the definition of App\\Worker::dispatch.",
            3,
            true,
            true,
        )
        .unwrap();
        let candidates = lookup.candidates.unwrap();
        assert_eq!(candidates.len(), 2);
        assert!(candidates
            .iter()
            .any(|item| item.path == "long.php" && !item.evidence_included));
        assert_eq!(lookup.context.files.len(), 1);
        assert_eq!(lookup.context.files[0].path, "short.php");
        assert!(lookup.context.incomplete);
    }

    #[test]
    fn qualified_rank_bonus_beats_comment_decoys_without_boosting_unqualified_search() {
        let home = tempfile::tempdir().unwrap();
        std::fs::write(
            home.path().join("Binding.php"),
            "<?php\nnamespace App\\Tasks;\nclass Worker {\npublic function dispatch() {\nreturn 7;\n}\n}\n",
        ).unwrap();
        for suffix in ["Alpha", "Beta", "Gamma", "Delta", "Epsilon"] {
            std::fs::write(
                home.path().join(format!("WorkerDispatch{suffix}.php")),
                "<?php\n/* definition\nnamespace App\\Tasks;\nclass Worker {\npublic function dispatch() {\nreturn 999;\n}\n}\n*/\n",
            ).unwrap();
        }
        let project = Project::new(home.path()).unwrap();
        let qualified = "Find the definition of App\\Tasks\\Worker::dispatch.";
        let original = retrieve_lab_php_namespace(&project, qualified, 3, true, true).unwrap();
        assert!(original.candidates.unwrap().is_empty());
        let ranked = retrieve_lab_php_namespace_ranked(&project, qualified, 3, true, true).unwrap();
        let candidates = ranked.candidates.unwrap();
        assert_eq!(candidates.len(), 1);
        assert_eq!(candidates[0].path, "Binding.php");
        assert!(candidates[0].evidence_included);
        assert_eq!(ranked.context.files.len(), 1);
        let unqualified = retrieve_lab_php_namespace_ranked(
            &project,
            "Find the definition of Worker::dispatch.",
            3,
            true,
            true,
        )
        .unwrap();
        assert!(unqualified.candidates.unwrap().is_empty());
    }

    #[test]
    fn guarded_rank_bonus_preserves_full_method_above_line_cutoff() {
        let home = tempfile::tempdir().unwrap();
        let body = format!(
            "<?php declare(strict_types=1);\nnamespace App;\nclass Worker {{\npublic function dispatch() {{\n{}return '?>';\n}}\n}}\n",
            "    // room for a method above the line limit\n".repeat(18)
        );
        std::fs::write(home.path().join("binding.php"), body).unwrap();
        for suffix in ["Alpha", "Beta", "Gamma", "Delta", "Epsilon"] {
            std::fs::write(
                home.path().join(format!("WorkerDispatch{suffix}.php")),
                "<?php\n/* definition\nnamespace App;\nclass Worker {\npublic function dispatch() {\nreturn 999;\n}\n}\n*/\n",
            ).unwrap();
        }
        let project = Project::new(home.path()).unwrap();
        let task = "Find the definition of App\\Worker::dispatch.";
        let lookup = retrieve_lab_php_namespace_candidate(&project, task, 3, true, true, true, false).unwrap();
        assert!(lookup.candidates.unwrap().is_empty());
        let lookup = retrieve_lab_php_namespace_candidate(&project, task, 3, true, true, true, true).unwrap();
        let candidates = lookup.candidates.unwrap();
        assert_eq!(candidates.len(), 1);
        assert_eq!(candidates[0].path, "binding.php");
        assert!(candidates[0].evidence_included);
        let regions = lookup.regions[0].as_ref().unwrap();
        assert_eq!((regions[0].first_line, regions[0].last_line), (4, 24));
        assert!(regions[0].text.ends_with("return '?>';\n}\n"));
    }

    #[test]
    fn ranking_and_evidence_checks_do_not_share_stale_owner_matches() {
        let home = tempfile::tempdir().unwrap();
        let path = home.path().join("Worker.php");
        let matching = "<?php\nnamespace App;\nclass Worker {\npublic function dispatch() {\nreturn 1;\n}\n}\n";
        let different = matching.replace("dispatch", "register");
        assert_eq!(matching.len(), different.len());
        let task = "Find the definition of App\\Worker::dispatch.";
        let subject = namespace_subject(task).unwrap();
        let project = Project::new(home.path()).unwrap();
        for matched_during_ranking in [true, false] {
            let (old, new) = if matched_during_ranking {
                (matching, different.as_str())
            } else {
                (different.as_str(), matching)
            };
            std::fs::write(&path, old).unwrap();
            let bonus = |_: &str, source: &str| {
                let matched = namespaced_method(source, &subject, false).is_some();
                assert_eq!(matched, matched_during_ranking);
                std::fs::write(&path, new).unwrap();
                if matched {
                    1000
                } else {
                    0
                }
            };
            let mut seen = None;
            let mut observe =
                |excerpt: &ContextExcerpt, snapshot: Option<&str>, _: Option<&[u32]>| {
                    let source = snapshot.unwrap_or(&excerpt.read.text);
                    seen = Some(namespaced_method(source, &subject, false).is_some());
                };
            let output = retrieve_lab_with_excerpt::<false>(
                &project,
                task,
                LabRetrieval::Normalized,
                Some(false),
                Some((&mut observe, false)),
                Some(&bonus),
            )
            .unwrap();
            assert_eq!(output.files.len(), 1);
            assert_eq!(output.files[0].text, new);
            assert_eq!(seen, Some(!matched_during_ranking));
        }
    }

    #[test]
    fn method_budget_charges_utf8_bytes_crlf_and_labels() {
        let prefix = "// prefix\r\n";
        let start = 1;
        let end = 4;
        let body =
            |padding: &str| format!("function close() {{\r\n    return '{padding}';\r\n}}\r\n");
        let available = FILE_BYTES - region_overhead(start + 1, end, false) - body("").len();
        let mut padding = "é".repeat(available / 2);
        if available % 2 != 0 {
            padding.push('x');
        }
        let source = format!("{prefix}{}", body(&padding));
        let exact = method_region(&source, start, end, None).unwrap();
        assert_eq!(exact.start_byte, prefix.len());
        assert_eq!(exact.end_byte, source.len());
        assert_eq!(
            exact.text.len() + region_overhead(start + 1, end, false),
            FILE_BYTES
        );
        padding.push('x');
        assert!(method_region(&format!("{prefix}{}", body(&padding)), start, end, None).is_none());
    }

    #[test]
    fn byte_budget_does_not_combine_methods_in_unsupported_multi_namespace_source() {
        let home = tempfile::tempdir().unwrap();
        let body = "<?php\nnamespace Lab;\nclass Invoice {\n public function close() {\n return 1;\n }\n}\nnamespace Archive;\nclass Invoice {\n public function close() {\n return 2;\n }\n}\n";
        std::fs::write(home.path().join("invoice.php"), body).unwrap();
        let project = Project::new(home.path()).unwrap();
        let task = "Find the definition of Lab\\Invoice::close.";
        let baseline = retrieve_lab_php_namespace(&project, task, 3, true, true).unwrap();
        let measured =
            retrieve_lab_php_namespace_byte_budgeted(&project, task, 3, true, true).unwrap();
        assert!(baseline.candidates.unwrap().is_empty());
        assert!(measured.candidates.unwrap().is_empty());
        assert_eq!(measured.regions, baseline.regions);
        assert_eq!(measured.context.ranges, baseline.context.ranges);
        assert_eq!(measured.context.files[0].text, body);
    }
}
