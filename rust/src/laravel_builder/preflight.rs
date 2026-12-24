//! Advisory inspection only. Use trusted local trees without concurrent writers.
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

// Only a final TinyBuilder namespace directory may be missing. The
// migrations directory and the application's other base directories must exist.
fn destination(root: &Path, relative: &str) -> Result<Option<String>> {
    let mut path = root.to_owned();
    let mut parts = relative.split('/').peekable();
    while let Some(part) = parts.next() {
        path.push(part);
        let leaf = parts.peek().is_none();
        match fs::symlink_metadata(&path) {
            Ok(meta) => {
                ensure!(
                    !link_like(&meta),
                    "link or reparse point at {}",
                    path.strip_prefix(root)?.display()
                );
                ensure!(!leaf, "destination already exists");
                ensure!(
                    meta.is_dir(),
                    "not a directory at {}",
                    path.strip_prefix(root)?.display()
                );
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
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

pub fn run(bundle: &Path, project: &Path) -> Result<()> {
    let source = local_root(bundle).context("BLOCKED: missing or unsafe bundle directory")?;
    let plan = verified_export(&source)
        .context("BLOCKED: incomplete, unsafe or changed export. Use the same builder version")?;
    let app = local_root(project).context("BLOCKED: missing or unsafe project directory")?;
    let mut out = io::stdout().lock();
    writeln!(
        out,
        "Read-only Laravel preflight for {} (table {})",
        plan.spec.model, plan.spec.table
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
    let composer = app
        .read_complete("composer.json", 32 * 1024)
        .ok()
        .and_then(|raw| serde_json::from_slice::<Object<Composer>>(&raw).ok());
    if !composer.is_some_and(|Object(c)| declares_13(&c.require.0.framework)) {
        blocked = true;
        writeln!(
            out,
            "BLOCKED: cannot verify a supported Laravel 13 declaration in composer.json"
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
    match routes {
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
    writeln!(out, "Review route groups, dynamic and named routes, class and table conflicts and migration order.")?;
    writeln!(
        out,
        "Confirm installed Laravel 13, bigint users, web authentication and CSRF."
    )?;
    ensure!(!blocked, "BLOCKED: resolve findings before integration");
    writeln!(out, "REVIEW REQUIRED: route availability and app compatibility are unverified. No files written.")?;
    out.flush()?;
    Ok(())
}
