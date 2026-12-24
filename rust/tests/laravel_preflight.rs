use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    process::Command,
};
use tempfile::TempDir;

const COMPOSER: &str = r#"{"require":{"laravel/framework":"^13.0"},"extra":"PRIVATE_SENTINEL"}"#;
const MODEL: &str = "app/Models/TinyBuilder/Note.php";

fn fixture(blade: bool) -> TempDir {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    for folder in [
        "app/Models",
        "app/Http/Controllers",
        "database/migrations",
        "resources/views",
        "routes",
    ] {
        fs::create_dir_all(dir.join("site").join(folder)).unwrap();
    }
    fs::write(dir.join("site/composer.json"), COMPOSER).unwrap();
    fs::write(
        dir.join("site/routes/web.php"),
        "<?php\nrequire $dynamic; // PRIVATE_SENTINEL",
    )
    .unwrap();
    fs::write(dir.join("site/.env"), "PRIVATE_SENTINEL").unwrap();
    let spec = serde_json::json!({
        "schema":1, "model":"Note", "table":"notes", "slug":"notes",
        "migration":"2026_12_24_120000", "web_ui":blade,
        "fields":[{"name":"title","kind":"string","nullable":false}]
    });
    fs::write(dir.join("spec.json"), spec.to_string()).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_tinybuilder"))
        .current_dir(dir)
        .args(["laravel-plan", "--spec", "spec.json", "--emit", "bundle"])
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    tmp
}

fn inspect(dir: &Path, project: &str, code: i32) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_tinybuilder"))
        .current_dir(dir)
        .args([
            "laravel-preflight",
            "--bundle",
            "bundle",
            "--project",
            project,
        ])
        .output()
        .unwrap();
    let report = String::from_utf8([out.stdout, out.stderr].concat()).unwrap();
    assert!(!report.contains("PRIVATE_SENTINEL"));
    assert_eq!(out.status.code(), Some(code), "{report}");
    assert_eq!(report.contains("BLOCKED"), code == 1);
    assert_eq!(report.contains("REVIEW REQUIRED"), code == 3);
    report
}

fn snapshot(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut result = BTreeMap::new();
    for entry in fs::read_dir(root).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            result.extend(snapshot(&path));
            result.insert(path, Vec::new());
        } else {
            result.insert(path.clone(), fs::read(path).unwrap());
        }
    }
    result
}

#[test]
fn dynamic_routes_never_certify_a_clean_install_or_write_files() {
    let tmp = fixture(true);
    let dir = tmp.path();
    let before = snapshot(dir);
    let report = inspect(dir, "site", 3);
    let plan: serde_json::Value =
        serde_json::from_slice(&fs::read(dir.join("bundle/tinybuilder-plan.json")).unwrap())
            .unwrap();
    for artifact in plan["files"].as_array().unwrap() {
        assert!(report.contains(artifact["path"].as_str().unwrap()));
    }
    assert!(report.contains(plan["registration"].as_str().unwrap()));
    assert!(report.contains("/tinybuilder/notes/manage"));
    assert!(report.contains("manually") && report.contains("unverified"));
    assert_eq!(snapshot(dir), before);
}

#[test]
fn api_only_does_not_require_views_or_suggest_a_management_route() {
    let tmp = fixture(false);
    let dir = tmp.path();
    fs::remove_dir(dir.join("site/resources/views")).unwrap();
    let report = inspect(dir, "site", 3);
    assert!(!report.contains("resources/views") && !report.contains("/manage"));
    assert!(report.contains("routes/tinybuilder/notes.php"));
}

#[test]
fn collisions_and_literal_routes_block_even_when_other_paths_are_missing() {
    let tmp = fixture(true);
    let dir = tmp.path();
    let model = dir.join("site").join(MODEL);
    fs::create_dir(model.parent().unwrap()).unwrap();
    fs::write(&model, "PRIVATE_SENTINEL").unwrap();
    fs::write(
        dir.join("site/routes/web.php"),
        "<?php require __DIR__.'/tinybuilder/notes.php';",
    )
    .unwrap();
    let before = snapshot(dir);
    let report = inspect(dir, "site", 1);
    assert!(report.contains("Note.php: BLOCKED: destination already exists"));
    assert!(report.contains("possible existing route"));
    assert_eq!(snapshot(dir), before);
    fs::remove_file(model).unwrap();
    fs::write(
        dir.join("site/routes/web.php"),
        "<?php // tinybuilder.notes.manage",
    )
    .unwrap();
    assert!(inspect(dir, "site", 1).contains("possible existing route"));
}

#[test]
fn absent_or_unsafe_application_and_changed_bundle_fail_closed() {
    let tmp = fixture(true);
    let dir = tmp.path();
    inspect(dir, "missing", 1);
    assert!(!dir.join("missing").exists());
    let migrations = dir.join("site/database/migrations");
    fs::remove_dir(&migrations).unwrap();
    assert!(inspect(dir, "site", 1).contains("missing application directory"));
    fs::write(&migrations, "PRIVATE_SENTINEL").unwrap();
    assert!(inspect(dir, "site", 1).contains("not a directory"));
    fs::write(dir.join("bundle").join(MODEL), "PRIVATE_SENTINEL").unwrap();
    assert!(inspect(dir, "site", 1).contains("changed export"));
    fs::write(
        dir.join("bundle/tinybuilder-plan.json"),
        r#"{"spec":{},"files":[{"path":"../site/.env"}]}"#,
    )
    .unwrap();
    assert!(inspect(dir, "site", 1).contains("changed export"));
}

#[test]
fn metadata_must_be_bounded_regular_single_link_and_supported() {
    let tmp = fixture(true);
    let dir = tmp.path();
    let composer = dir.join("site/composer.json");
    for bad in [
        COMPOSER.replace("^13.0", "^12.0"),
        r#"[["^13.0"]]"#.into(),
        "PRIVATE_SENTINEL".into(),
        format!("{COMPOSER}{}", " ".repeat(32768)),
    ] {
        fs::write(&composer, bad).unwrap();
        assert!(inspect(dir, "site", 1).contains("composer.json"));
    }
    fs::write(&composer, COMPOSER).unwrap();
    fs::hard_link(&composer, dir.join("second")).unwrap();
    inspect(dir, "site", 1);
    fs::remove_file(dir.join("second")).unwrap();
    let web = dir.join("site/routes/web.php");
    fs::write(&web, "PRIVATE_SENTINEL").unwrap();
    inspect(dir, "site", 1);
    fs::write(&web, format!("<?php {}", "x".repeat(32769))).unwrap();
    inspect(dir, "site", 1);
    fs::remove_file(&web).unwrap();
    inspect(dir, "site", 1);
    fs::hard_link(dir.join("site/.env"), web).unwrap();
    inspect(dir, "site", 1);
}

#[cfg(unix)]
#[test]
fn links_at_root_parent_destination_and_metadata_are_rejected() {
    use std::os::unix::fs::symlink;
    let tmp = fixture(true);
    let dir = tmp.path();
    symlink("site", dir.join("alias")).unwrap();
    inspect(dir, "alias", 1);
    symlink(".", dir.join("via")).unwrap();
    inspect(dir, "via/site", 1);
    let link = dir.join("site/app/Models/TinyBuilder");
    symlink("../../resources", &link).unwrap();
    assert!(inspect(dir, "site", 1).contains("link or reparse"));
    fs::remove_file(&link).unwrap();
    fs::create_dir(&link).unwrap();
    symlink("dangling", link.join("Note.php")).unwrap();
    assert!(inspect(dir, "site", 1).contains("link or reparse"));
    fs::remove_file(link.join("Note.php")).unwrap();
    let web = dir.join("site/routes/web.php");
    fs::remove_file(&web).unwrap();
    symlink("../.env", web).unwrap();
    inspect(dir, "site", 1);
}
