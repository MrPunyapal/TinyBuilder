//! Advisory inspection with optional external patch export. Use stable, trusted local trees.
use super::{plan, Bundle, Object, MAX_BUNDLE};
use crate::project::{link_like, Project};
use anyhow::{ensure, Context, Result};
use serde::Deserialize;
use std::{
    fs,
    io::{self, Write},
    path::{Component, Path},
};

// Check ancestors from the top before Project::new canonicalizes the root.
fn local_root(path: &Path) -> Result<Project> {
    ensure!(!path.as_os_str().is_empty(), "Missing directory");
    let mut named = false;
    for part in path.components() {
        match part {
            Component::Normal(_name) => {
                named = true;
                #[cfg(windows)]
                {
                    let name = _name.to_str().context("Invalid path")?;
                    ensure!(
                        !name.contains(':') && !name.ends_with([' ', '.']),
                        "Ambiguous path"
                    );
                }
            }
            Component::ParentDir => ensure!(!named, "Embedded traversal"),
            #[cfg(windows)]
            Component::Prefix(p) => {
                use std::path::Prefix;
                ensure!(
                    matches!(p.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_))
                        && path.is_absolute(),
                    "Local path required"
                );
            }
            _ => {}
        }
    }
    let path = std::path::absolute(path)?;
    #[cfg(windows)]
    {
        use std::path::Prefix;
        let Some(Component::Prefix(p)) = path.components().next() else {
            anyhow::bail!("Local path required")
        };
        let (Prefix::Disk(letter) | Prefix::VerbatimDisk(letter)) = p.kind() else {
            anyhow::bail!("Local path required")
        };
        extern "system" {
            fn GetDriveTypeW(root: *const u16) -> u32;
        }
        let drive = [letter as u16, 58, 92, 0];
        ensure!(
            unsafe { GetDriveTypeW(drive.as_ptr()) } == 3,
            "Fixed local drive required"
        );
    }
    for dir in path
        .ancestors()
        .filter(|p| p.is_absolute())
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
    {
        let meta = fs::symlink_metadata(dir)?;
        ensure!(meta.is_dir() && !link_like(&meta), "Unsafe directory");
    }
    Project::new(&path)
}

fn verified_export(root: &Project) -> Result<Bundle> {
    let raw = root.read_complete("tinybuilder-plan.json", 3 * MAX_BUNDLE)?;
    let manifest: serde_json::Value = serde_json::from_slice(&raw)?;
    // Never open paths supplied by the manifest. Only the planner chooses names.
    let bundle = plan(&serde_json::to_vec(&manifest["spec"])?)?;
    ensure!(serde_json::to_vec_pretty(&bundle)? == raw, "Plan mismatch");
    for file in &bundle.files {
        ensure!(
            root.read_complete(&file.path, file.bytes)? == file.content.as_bytes(),
            "File mismatch"
        );
    }
    Ok(bundle)
}

#[derive(Deserialize)]
struct Composer {
    require: Object<Dependencies>,
}
#[derive(Deserialize)]
struct Dependencies {
    #[serde(rename = "laravel/framework")]
    framework: String,
}

// A declaration is only a hint. Do not follow paths or load the application's autoloader.
fn declares_app_mapping(raw: &[u8]) -> bool {
    let Ok(doc) = serde_json::from_slice::<serde_json::Value>(raw) else {
        return false;
    };
    let conventional = |path: &serde_json::Value| {
        matches!(path.as_str(), Some("app/" | "app" | "./app/" | "./app"))
    };
    match &doc["autoload"]["psr-4"]["App\\"] {
        serde_json::Value::Array(paths) => {
            // One conventional path must not hide a malformed sibling.
            paths.iter().all(|value| {
                value.as_str().is_some_and(|path| {
                    !path.trim().is_empty() && !path.chars().any(char::is_control)
                })
            }) && paths.iter().any(conventional)
        }
        path => conventional(path),
    }
}

// Recognize a narrow set of declarations. Never infer the installed version.
fn declares_13(s: &str) -> bool {
    let version = s.strip_prefix(['^', '~']).unwrap_or(s);
    let parts: Vec<_> = version.split('.').collect();
    matches!(parts.as_slice(), ["13"] | ["13", _] | ["13", _, _])
        && parts.iter().enumerate().skip(1).all(|(i, p)| {
            (i + 1 == parts.len() && *p == "*" && version == s)
                || (!p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
        })
}

#[test]
fn framework_declaration_is_deliberately_narrow() {
    for accepted in ["^13.0", "~13.2.1", "13.*", "13.49.0"] {
        assert!(declares_13(accepted));
    }
    for rejected in [
        "",
        "13.",
        "^12.0 || ^13.0",
        "130.0",
        "13.*.3",
        ">=13",
        "^13.*",
        "dev-main",
    ] {
        assert!(!declares_13(rejected));
    }
}

// Planned components are ASCII. Check every sibling, even after an exact match:
// a case-sensitive checkout can contain both spellings. Never open siblings.
fn exact_component(parent: &Path, part: &str) -> Result<bool> {
    const MAX_SIBLINGS: usize = 4096;
    let mut exact = false;
    let entries = fs::read_dir(parent).context("cannot list destination directory")?;
    for (index, entry) in entries.enumerate() {
        ensure!(
            index < MAX_SIBLINGS,
            "destination directory exceeds {MAX_SIBLINGS} entries"
        );
        let name = entry
            .context("cannot inspect destination entry")?
            .file_name();
        let bytes = name.as_encoded_bytes();
        if bytes.eq_ignore_ascii_case(part.as_bytes()) {
            ensure!(bytes == part.as_bytes(), "case-only destination conflict");
            ensure!(!exact, "ambiguous destination");
            exact = true;
        }
    }
    Ok(exact)
}

// Only a final TinyBuilder namespace directory may be missing. The
// migrations directory and the application's other base directories must exist.
fn destination(root: &Path, relative: &str) -> Result<Option<String>> {
    let mut path = root.to_owned();
    let mut parts = relative.split('/').peekable();
    while let Some(part) = parts.next() {
        let exact = exact_component(&path, part)?;
        path.push(part);
        let leaf = parts.peek().is_none();
        match fs::symlink_metadata(&path) {
            Ok(meta) => {
                ensure!(
                    !link_like(&meta),
                    "link or reparse point at {}",
                    path.strip_prefix(root)?.display()
                );
                ensure!(exact, "ambiguous destination");
                ensure!(!leaf, "destination already exists");
                ensure!(
                    meta.is_dir(),
                    "not a directory at {}",
                    path.strip_prefix(root)?.display()
                );
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                ensure!(!exact, "cannot verify destination");
                if leaf {
                    return Ok(None);
                }
                let dir = path.strip_prefix(root)?.display().to_string();
                ensure!(
                    part.eq_ignore_ascii_case("tinybuilder") && parts.count() == 1,
                    "missing application directory {dir}"
                );
                return Ok(Some(dir));
            }
            Err(_) => anyhow::bail!("cannot inspect destination"),
        }
    }
    anyhow::bail!("empty path")
}

// Exact allowlist: patch context must never include arbitrary application text.
const STARTER: &str = "<?php\n\nuse Illuminate\\Support\\Facades\\Route;\n\nRoute::get('/', function () {\n    return view('welcome');\n});\n";

fn review_patch(plan: &Bundle, routes: &str) -> Result<String> {
    use std::fmt::Write;
    ensure!(matches!(routes, "<?php\n" | STARTER),
        "BLOCKED: patch export requires the exact LF Laravel starter or a bare <?php line. Review routes/web.php manually");
    let mut patch = String::new();
    for file in &plan.files {
        // Only regenerated planner paths and bytes can reach the patch writer.
        let path = &file.path;
        ensure!(
            path.split('/')
                .all(|s| !matches!(s, "" | "." | ".." | ".git")
                    && s.bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"_.-".contains(&b))),
            "BLOCKED: unsupported patch path"
        );
        ensure!(
            file.content.ends_with('\n') && !file.content.contains(['\r', '\0']),
            "BLOCKED: unsupported patch content"
        );
        writeln!(patch, "diff --git a/{path} b/{path}\nnew file mode 100644\n--- /dev/null\n+++ b/{path}\n@@ -0,0 +1,{} @@",file.content.lines().count())?;
        for line in file.content.lines() {
            writeln!(patch, "+{line}")?;
        }
    }
    // Existing route file: preserve all lines as context, with no mode change.
    let count = routes.lines().count();
    writeln!(patch, "diff --git a/routes/web.php b/routes/web.php\n--- a/routes/web.php\n+++ b/routes/web.php\n@@ -1,{count} +1,{} @@",count+1)?;
    for line in routes.lines() {
        writeln!(patch, " {line}")?;
    }
    writeln!(patch, "+{}", plan.registration)?;
    Ok(patch)
}

fn save_patch(output: &Path, bundle: &Project, app: &Project, bytes: &[u8]) -> Result<()> {
    let name = output
        .file_name()
        .and_then(|n| n.to_str())
        .context("Missing filename")?;
    let stem = name.strip_suffix(".patch").context("Expected .patch")?;
    ensure!(
        output.as_os_str().as_encoded_bytes().ends_with(b".patch")
            && (1..=80).contains(&stem.len())
            && !super::device(stem)
            && stem.as_bytes()[0].is_ascii_alphanumeric()
            && stem
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b)),
        "Invalid filename"
    );
    let parent = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let dir = local_root(parent)?;
    ensure!(
        bundle.root().parent() == Some(dir.root())
            && app.root().parent() == Some(dir.root())
            && bundle.root() != app.root(),
        "Expected siblings"
    );
    let target = dir.root().join(name);
    ensure!(
        matches!(target.symlink_metadata(), Err(e) if e.kind() == io::ErrorKind::NotFound),
        "Path occupied"
    );
    let mut temp = tempfile::NamedTempFile::new_in(dir.root())?;
    temp.write_all(bytes)?;
    temp.as_file().sync_all()?;
    temp.persist_noclobber(target)?;
    Ok(())
}

pub fn run(bundle: &Path, project: &Path) -> Result<()> {
    inspect(bundle, project, None)
}

pub fn inspect(bundle: &Path, project: &Path, patch: Option<&Path>) -> Result<()> {
    let source = local_root(bundle).context("BLOCKED: missing or unsafe bundle directory")?;
    let plan = verified_export(&source)
        .context("BLOCKED: incomplete, unsafe or changed export. Use the same builder version")?;
    let app = local_root(project).context("BLOCKED: missing or unsafe project directory")?;
    let mut out = io::stdout().lock();
    writeln!(
        out,
        "{} Laravel preflight for {} (table {})",
        if patch.is_some() {
            "Review patch |"
        } else {
            "Read-only"
        },
        plan.spec.model,
        plan.spec.table
    )?;
    writeln!(out, "Planned destinations relative to the project root")?;
    let mut blocked = false;
    for file in &plan.files {
        write!(out, "{}: ", file.path)?;
        match destination(app.root(), &file.path) {
            Ok(None) => writeln!(out, "absent")?,
            Ok(Some(dir)) => writeln!(out, "absent (create {dir} manually)")?,
            Err(err) => {
                blocked = true;
                writeln!(out, "BLOCKED: {err}")?;
            }
        }
    }
    let raw = app.read_complete("composer.json", 32 * 1024).ok();
    let composer = raw
        .as_deref()
        .and_then(|raw| serde_json::from_slice::<Object<Composer>>(raw).ok());
    if !composer.is_some_and(|Object(c)| declares_13(&c.require.0.framework)) {
        blocked = true;
        writeln!(
            out,
            "BLOCKED: cannot verify a supported Laravel 13 declaration in composer.json"
        )?;
    } else if !raw.as_deref().is_some_and(declares_app_mapping) {
        writeln!(
            out,
            "Check Composer autoloading: could not confirm a standard PSR-4 mapping from App\\ to app/. Verify the generated model and controller resolve before integration."
        )?;
    }
    let prefix = format!("tinybuilder/{}", plan.spec.slug);
    writeln!(
        out,
        "Check /{prefix} and review this registration for routes/web.php\n  {}",
        plan.registration
    )?;
    if plan.spec.web_ui {
        writeln!(
            out,
            "Blade management /{prefix}/manage (tinybuilder.{}.manage)",
            plan.spec.slug
        )?;
    }
    let routes = app
        .read("routes/web.php")
        .ok()
        .filter(|r| !r.truncated && r.text.trim_start().starts_with("<?php"));
    match &routes {
        None => {
            blocked = true;
            writeln!(
                out,
                "BLOCKED: routes/web.php is missing, unsafe, oversized or lacks a PHP opening tag"
            )?;
        }
        Some(routes) => {
            let text = routes.text.to_ascii_lowercase();
            if text.contains(&prefix) || text.contains(&format!("tinybuilder.{}.", plan.spec.slug))
            {
                blocked = true;
                writeln!(out, "BLOCKED: possible existing route or registration (literal match, including comments)")?;
            }
        }
    }
    writeln!(out, "For manual registration, insert once in active PHP before any closing tag and outside unintended route groups.")?;
    writeln!(out, "Review route groups, dynamic and named routes, class and table conflicts and migration order.")?;
    writeln!(
        out,
        "Confirm installed Laravel 13, bigint users, web authentication and CSRF."
    )?;
    ensure!(!blocked, "BLOCKED: resolve findings before integration");
    if let Some(output) = patch {
        let routes = routes.context("BLOCKED: missing routes")?;
        let text = review_patch(&plan, &routes.text)?;
        save_patch(output, &source, &app, text.as_bytes()).context(
            "BLOCKED: use a new NAME.patch beside the sibling project and bundle directories",
        )?;
        writeln!(
            out,
            "Exported {} (SHA-256 {})",
            crate::terminal(&output.display().to_string()),
            super::sha(&text)
        )?;
        writeln!(out, "REVIEW REQUIRED: no patch applied. Route availability and app compatibility are unverified.")?;
    } else {
        writeln!(out, "REVIEW REQUIRED: route availability and app compatibility are unverified. No files written.")?;
    }
    out.flush()?;
    Ok(())
}
