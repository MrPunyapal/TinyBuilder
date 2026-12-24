//! Narrow opt-in PHP source-reference retrieval. No dynamic resolution or execution.
use super::{
    budgeted::admit, hits, identifier_terms, normalized_words, ranked_paths,
    retrieve_lab_budgeted_normalized, BudgetedNormalized, FILE_LIMIT,
};
use crate::project::Project;
use anyhow::{ensure, Result};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

const MAX_IMPORTS: usize = 16;
const MAX_ANCHORS: usize = 2;

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct SourceEdge {
    pub anchor: String,
    pub target: String,
}

pub struct ReferenceLab {
    pub budget: BudgetedNormalized,
    /// Proposed literal class references. A target may not fit the final pack.
    pub proposed_edges: Vec<SourceEdge>,
}

#[derive(Deserialize)]
struct Composer {
    autoload: Autoload,
}
#[derive(Deserialize)]
struct Autoload {
    #[serde(rename = "psr-4")]
    psr4: Psr4,
}
#[derive(Deserialize)]
struct Psr4 {
    #[serde(rename = "App\\")]
    app: String,
}

fn app_mapping(project: &Project) -> bool {
    project
        .read("composer.json")
        .ok()
        .filter(|r| !r.truncated)
        .and_then(|r| serde_json::from_str::<Composer>(&r.text).ok())
        .is_some_and(|c| c.autoload.psr4.app == "app/")
}

fn identifier(name: &str) -> bool {
    let mut b = name.bytes();
    name.len() <= 80
        && b.next()
            .is_some_and(|x| x.is_ascii_alphabetic() || x == b'_')
        && b.all(|x| x.is_ascii_alphanumeric() || x == b'_')
}

fn qualified(name: &str) -> bool {
    !name.is_empty() && name.len() <= 240 && name.split('\\').all(identifier)
}

/// Replace literal/comment bytes with spaces, preserving code and line offsets.
/// Unsupported mode transitions and heredoc/nowdoc are deliberately rejected.
fn mask(source: &str) -> Option<String> {
    if source.lines().next()?.trim() != "<?php"
        || source.contains("?>")
        || source.contains("<<<")
        || source.to_ascii_lowercase().contains("__halt_compiler")
    {
        return None;
    }
    let mut out = source.as_bytes().to_vec();
    let b = source.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i..].starts_with(b"/*") {
            let start = i;
            i += 2;
            while i + 1 < b.len() && !b[i..].starts_with(b"*/") {
                i += 1
            }
            if i + 1 >= b.len() {
                return None;
            }
            i += 2;
            for x in &mut out[start..i] {
                if *x != b'\n' && *x != b'\r' {
                    *x = b' '
                }
            }
        } else if b[i..].starts_with(b"//") || (b[i] == b'#' && !b[i..].starts_with(b"#[")) {
            let start = i;
            while i < b.len() && b[i] != b'\n' {
                i += 1
            }
            for x in &mut out[start..i] {
                if *x != b'\r' {
                    *x = b' '
                }
            }
        } else if matches!(b[i], b'\'' | b'"' | 96) {
            let mark = b[i];
            let start = i;
            i += 1;
            let mut closed = false;
            while i < b.len() {
                if b[i] == b'\\' {
                    i += 2;
                    continue;
                }
                if b[i] == mark {
                    i += 1;
                    closed = true;
                    break;
                }
                i += 1;
            }
            if !closed || i > b.len() {
                return None;
            }
            for x in &mut out[start..i] {
                if *x != b'\n' && *x != b'\r' {
                    *x = b' '
                }
            }
        } else {
            i += 1
        }
    }
    String::from_utf8(out).ok()
}

#[derive(Debug)]
struct Header {
    namespace: Option<String>,
    imports: BTreeMap<String, String>,
    body: String,
}

fn insert_import(imports: &mut BTreeMap<String, String>, prefix: &str, member: &str) -> Option<()> {
    let parts = member.split_ascii_whitespace().collect::<Vec<_>>();
    let (path, alias) = match parts.as_slice() {
        [p] => (*p, p.rsplit('\\').next()?),
        [p, "as", a] => (*p, *a),
        _ => return None,
    };
    let path = path.strip_prefix('\\').unwrap_or(path);
    let fqn = format!("{prefix}{path}");
    if !qualified(&fqn)
        || !identifier(alias)
        || imports.keys().any(|k| k.eq_ignore_ascii_case(alias))
    {
        return None;
    }
    imports.insert(alias.to_owned(), fqn);
    Some(())
}

fn parse_import(line: &str, imports: &mut BTreeMap<String, String>) -> Option<()> {
    let request = line.strip_prefix("use ")?.strip_suffix(';')?.trim();
    if request.starts_with("function ") || request.starts_with("const ") {
        return None;
    }
    if let Some((prefix, members)) = request.split_once('{') {
        if !prefix.ends_with('\\') || !qualified(prefix.trim_end_matches('\\')) {
            return None;
        }
        let members = members.strip_suffix('}')?;
        for m in members.split(',') {
            insert_import(imports, prefix, m.trim())?;
        }
    } else {
        // Deliberately no comma-separated mixed import declarations.
        insert_import(imports, "", request)?;
    }
    Some(())
}

fn header(source: &str) -> Option<Header> {
    let code = mask(source)?;
    let mut namespace = None;
    let mut imports = BTreeMap::new();
    let mut body = String::new();
    let mut started = false;
    for (i, line) in code.lines().enumerate() {
        if i == 0 {
            continue;
        }
        let t = line.trim();
        if !started {
            if t.is_empty() || t == "declare(strict_types=1);" {
                continue;
            }
            if let Some(ns) = t.strip_prefix("namespace ") {
                let ns = ns.strip_suffix(';')?.trim();
                if namespace.is_some() || !imports.is_empty() || !qualified(ns) {
                    return None;
                }
                namespace = Some(ns.to_owned());
                continue;
            }
            if t.starts_with("use ") {
                parse_import(t, &mut imports)?;
                continue;
            }
            started = true;
        }
        body.push_str(line);
        body.push('\n');
    }
    let h = Header {
        namespace,
        imports,
        body,
    };
    // No more top-level namespace declarations; reject ambiguous/mixed source.
    if h.body
        .lines()
        .any(|l| l.trim_start().starts_with("namespace "))
    {
        return None;
    }
    Some(h)
}

fn tokens(code: &str) -> impl Iterator<Item = &str> {
    code.split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .filter(|s| !s.is_empty())
}

fn declared_owner(body: &str) -> Option<String> {
    // Only accept an unambiguous top-level declaration. Exclude Foo::class
    // and class-like strings/comments, already masked by header().
    let bytes = body.as_bytes();
    let mut i = 0;
    let mut depth = 0usize;
    let mut bracket = 0usize;
    let mut owners = Vec::new();
    while i < bytes.len() {
        match bytes[i] {
            b'{' => {
                depth += 1;
                i += 1
            }
            b'}' => {
                depth = depth.checked_sub(1)?;
                i += 1
            }
            b'[' => {
                bracket += 1;
                i += 1
            }
            b']' => {
                bracket = bracket.checked_sub(1)?;
                i += 1
            }
            b if b.is_ascii_alphabetic() || b == b'_' => {
                let start = i;
                i += 1;
                while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                    i += 1
                }
                if depth == 0
                    && bracket == 0
                    && matches!(&body[start..i], "class" | "interface" | "trait" | "enum")
                {
                    let previous = body[..start].trim_end();
                    if previous.ends_with("::") {
                        continue;
                    }
                    let rest = body[i..].trim_start();
                    let len = rest
                        .bytes()
                        .take_while(|b| b.is_ascii_alphanumeric() || *b == b'_')
                        .count();
                    let name = rest.get(..len)?;
                    if !identifier(name) {
                        return None;
                    }
                    owners.push(name.to_owned());
                }
            }
            _ => i += 1,
        }
    }
    if depth != 0 || bracket != 0 || owners.len() != 1 {
        return None;
    }
    owners.pop()
}

fn verified_target(project: &Project, fqn: &str) -> Option<(String, String)> {
    let suffix = fqn.strip_prefix("App\\")?;
    if !qualified(suffix) {
        return None;
    }
    let path = format!("app/{}.php", suffix.replace('\\', "/"));
    let read = project.read(&path).ok()?;
    if read.truncated || read.path != path {
        return None;
    }
    let target = header(&read.text)?;
    let (namespace, owner) = fqn.rsplit_once('\\')?;
    if target.namespace.as_deref() != Some(namespace)
        || declared_owner(&target.body).as_deref() != Some(owner)
    {
        return None;
    }
    Some((path, read.text))
}

fn app_path(path: &str) -> bool {
    [
        "app/",
        "routes/",
        "database/",
        "bootstrap/",
        "config/",
        "lang/",
        "resources/",
    ]
    .iter()
    .any(|prefix| path.starts_with(prefix))
}

fn reference_excluded_query(words: &[String]) -> bool {
    words.iter().any(|w| {
        matches!(
            w.as_str(),
            "test"
                | "tests"
                | "testing"
                | "documentation"
                | "document"
                | "docs"
                | "readme"
                | "composer"
                | "package"
                | "dependency"
                | "dependencies"
        )
    })
}

fn select_edge(project: &Project, anchor: &str, words: &[String]) -> Option<SourceEdge> {
    let read = project.read(anchor).ok()?;
    if read.truncated {
        return None;
    }
    let source = header(&read.text)?;
    let body_tokens = tokens(&source.body).collect::<BTreeSet<_>>();
    let mut candidates = Vec::new();
    for (alias, import) in source
        .imports
        .iter()
        .filter(|(a, p)| p.starts_with("App\\") && body_tokens.contains(a.as_str()))
        .take(MAX_IMPORTS)
    {
        let Some((path, text)) = verified_target(project, import) else {
            continue;
        };
        if path == anchor {
            continue;
        }
        let score = 10 * hits(&identifier_terms(&format!("{path} {alias}")), words)
            + 5 * hits(&identifier_terms(&text), words);
        if score > 0 {
            candidates.push((std::cmp::Reverse(score), path))
        }
    }
    candidates.sort();
    candidates.into_iter().next().map(|(_, target)| SourceEdge {
        anchor: anchor.to_owned(),
        target,
    })
}

pub fn retrieve_lab_laravel_references(
    project: &Project,
    task: &str,
    max_files: usize,
    source_budget: usize,
) -> Result<ReferenceLab> {
    ensure!(
        !task.trim().is_empty() && task.len() <= 8192,
        "Invalid task"
    );
    ensure!((1..=FILE_LIMIT).contains(&max_files), "Invalid file budget");
    ensure!(
        (1..=12 * 1024).contains(&source_budget),
        "Invalid source budget"
    );
    let words = normalized_words(task);
    if !app_mapping(project) || reference_excluded_query(&words) {
        return Ok(ReferenceLab {
            budget: retrieve_lab_budgeted_normalized(project, task, max_files, source_budget)?,
            proposed_edges: vec![],
        });
    }
    let (ranked, incomplete) = project.rank_with(
        &words,
        task,
        32,
        |path, words| {
            hits(
                &identifier_terms(path.rsplit('/').next().unwrap_or(path)),
                words,
            )
        },
        |text, words| hits(&identifier_terms(text), words),
        None,
    )?;
    let ranked = ranked_paths(project, task, ranked, 5);
    let (primary, secondary): (Vec<_>, Vec<_>) = ranked.into_iter().partition(|p| app_path(p));
    let ranked = primary.into_iter().chain(secondary).collect::<Vec<_>>();
    let edges = ranked
        .iter()
        .filter(|p| app_path(p) && p.ends_with(".php"))
        .take(MAX_ANCHORS)
        .filter_map(|p| select_edge(project, p, &words))
        .collect::<Vec<_>>();
    let mut seen = BTreeSet::new();
    let mut expanded = Vec::new();
    for path in ranked {
        if seen.insert(path.clone()) {
            expanded.push(path.clone());
        }
        for edge in edges.iter().filter(|e| e.anchor == path) {
            if seen.insert(edge.target.clone()) {
                expanded.push(edge.target.clone());
            }
        }
    }
    let budget = admit(project, expanded, incomplete, max_files, source_budget)?;
    Ok(ReferenceLab {
        budget,
        proposed_edges: edges,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::Path;
    fn write(root: &Path, path: &str, text: &str) -> Result<()> {
        let file = root.join(path);
        fs::create_dir_all(file.parent().unwrap())?;
        fs::write(file, text)?;
        Ok(())
    }
    fn composer(root: &Path) -> Result<()> {
        write(
            root,
            "composer.json",
            r#"{"autoload":{"psr-4":{"App\\":"app/"}}}"#,
        )
    }
    #[test]
    fn grouped_imports_and_code_references_not_comments() -> Result<()> {
        let d = tempfile::tempdir()?;
        composer(d.path())?;
        write(d.path(),"app/Policies/OrderPolicy.php","<?php\nnamespace App\\Policies;\nuse App\\Models\\{Order, Customer};\n// use App\\Models\\Secret;\nuse Vendor\\Order;\nclass OrderPolicy { function permit(Order $order) { return $order->available(); } }\n")?;
        // Duplicate alias from vendor fails the full header conservatively.
        let p = Project::new(d.path())?;
        assert!(select_edge(
            &p,
            "app/Policies/OrderPolicy.php",
            &normalized_words("order available")
        )
        .is_none());
        write(d.path(),"app/Policies/OrderPolicy.php","<?php\nnamespace App\\Policies;\nuse App\\Models\\{Order, Customer};\n// use App\\Models\\Secret;\nuse Vendor\\Remote;\nclass OrderPolicy { function permit(Order $order) { $s = 'Customer'; /* Secret */ return $order->available(); } }\n")?;
        write(
            d.path(),
            "app/Models/Order.php",
            "<?php\nnamespace App\\Models;\nclass Order { function available(){return true;} }\n",
        )?;
        write(d.path(),"app/Models/Customer.php","<?php\nnamespace App\\Models;\nclass Customer { function available(){return true;} }\n")?;
        let edge = select_edge(
            &p,
            "app/Policies/OrderPolicy.php",
            &normalized_words("order available"),
        )
        .unwrap();
        assert_eq!(edge.target, "app/Models/Order.php");
        Ok(())
    }
    #[test]
    fn aliases_and_exact_declaration_checks() -> Result<()> {
        let d = tempfile::tempdir()?;
        composer(d.path())?;
        write(d.path(),"app/Http/Controllers/OrderController.php","<?php\nnamespace App\\Http\\Controllers;\nuse App\\Services\\Inventory as Stock;\nclass OrderController { function submit(Stock $stock){ return $stock->reserve(); } }\n")?;
        write(
            d.path(),
            "app/Services/Inventory.php",
            "<?php\nnamespace App\\Services;\nclass Wrong { function reserve(){} }\n",
        )?;
        let p = Project::new(d.path())?;
        assert!(select_edge(
            &p,
            "app/Http/Controllers/OrderController.php",
            &normalized_words("reserve inventory")
        )
        .is_none());
        write(
            d.path(),
            "app/Services/Inventory.php",
            "<?php\nnamespace App\\Services;\nfinal class Inventory { function reserve(){} }\n",
        )?;
        let edge = select_edge(
            &p,
            "app/Http/Controllers/OrderController.php",
            &normalized_words("reserve inventory"),
        )
        .unwrap();
        assert_eq!(edge.target, "app/Services/Inventory.php");
        Ok(())
    }
    #[test]
    fn source_priority_and_explicit_test_fallback() -> Result<()> {
        let d = tempfile::tempdir()?;
        composer(d.path())?;
        write(
            d.path(),
            "tests/Feature/OrderActionTest.php",
            "<?php\n// order action test\n",
        )?;
        write(
            d.path(),
            "app/Actions/OrderAction.php",
            "<?php\nnamespace App\\Actions;\nclass OrderAction {function order(){}}\n",
        )?;
        let p = Project::new(d.path())?;
        let r = retrieve_lab_laravel_references(&p, "order action", 4, 1024)?;
        assert_eq!(
            r.budget.context.files[0].path,
            "app/Actions/OrderAction.php"
        );
        let q = "Find order action test";
        let base = retrieve_lab_budgeted_normalized(&p, q, 4, 1024)?;
        let out = retrieve_lab_laravel_references(&p, q, 4, 1024)?;
        assert_eq!(
            out.budget
                .context
                .files
                .iter()
                .map(|r| &r.path)
                .collect::<Vec<_>>(),
            base.context
                .files
                .iter()
                .map(|r| &r.path)
                .collect::<Vec<_>>()
        );
        assert!(out.proposed_edges.is_empty());
        Ok(())
    }
    #[test]
    fn missing_mapping_and_unsupported_sources_are_conservative() -> Result<()> {
        let d = tempfile::tempdir()?;
        write(
            d.path(),
            "app/Order.php",
            "<?php\nnamespace App;\nuse App\\Helper;\nclass Order {function go(Helper $h){}}\n",
        )?;
        let p = Project::new(d.path())?;
        let out = retrieve_lab_laravel_references(&p, "Find Order", 4, 1024)?;
        assert!(out.proposed_edges.is_empty());
        write(
            d.path(),
            "composer.json",
            r#"{"autoload":{"psr-4":{"App\\":"elsewhere/"}}}"#,
        )?;
        assert!(!app_mapping(&p));
        write(
            d.path(),
            "composer.json",
            r#"{"autoload":{"psr-4":{"App\\":"app/","App\\":"elsewhere/"}}}"#,
        )?;
        assert!(!app_mapping(&p));
        assert!(header("<?php\nnamespace App;\nuse App\\Helper;\nclass Order { function go(){return <<<TXT\nx\nTXT;} }").is_none());
        assert!(header("<?php\nnamespace App { class Order {} }").is_none());
        Ok(())
    }
    #[test]
    fn links_and_bad_limits_fail_closed() -> Result<()> {
        let d = tempfile::tempdir()?;
        let root = d.path().join("repo");
        fs::create_dir(&root)?;
        composer(&root)?;
        write(
            &root,
            "app/Order.php",
            "<?php\nnamespace App;\nuse App\\Helper;\nclass Order {function go(Helper $h){}}\n",
        )?;
        write(
            d.path(),
            "Outside.php",
            "<?php\nnamespace App;\nclass Helper {function go(){}}\n",
        )?;
        fs::hard_link(d.path().join("Outside.php"), root.join("app/Helper.php"))?;
        let p = Project::new(&root)?;
        assert!(verified_target(&p, "App\\Helper").is_none());
        let out = retrieve_lab_laravel_references(&p, "Find order helper go", 4, 1024)?;
        assert!(out.proposed_edges.is_empty());
        assert!(!out
            .budget
            .context
            .files
            .iter()
            .any(|f| f.path == "app/Helper.php"));
        assert!(retrieve_lab_laravel_references(&p, "order", 0, 1024).is_err());
        assert!(retrieve_lab_laravel_references(&p, "order", 4, 12289).is_err());
        Ok(())
    }
    #[test]
    fn promoted_edges_respect_existing_pack_budget() -> Result<()> {
        let d = tempfile::tempdir()?;
        composer(d.path())?;
        write(
            d.path(),
            "app/Order.php",
            "<?php\nnamespace App;\nuse App\\Helper;\nclass Order {function go(Helper $h){}}\n",
        )?;
        write(
            d.path(),
            "app/Helper.php",
            "<?php\nnamespace App;\nclass Helper {function go(){}}\n",
        )?;
        let p = Project::new(d.path())?;
        let q = "Find order helper go";
        let out = retrieve_lab_laravel_references(&p, q, 2, 1024)?;
        assert!(out
            .proposed_edges
            .iter()
            .any(|e| e.target == "app/Helper.php"));
        assert!(out.budget.context.files.len() <= 2 && out.budget.charged_source_bytes <= 1024);
        assert!(out.budget.context.files.iter().all(|f| !f.truncated));
        let tight = retrieve_lab_laravel_references(&p, q, 1, 1024)?;
        assert_eq!(tight.budget.context.files.len(), 1);
        Ok(())
    }
}
