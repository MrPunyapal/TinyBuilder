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
fn two_consistent_exports_can_require_different_approvals() {
    use sha2::{Digest, Sha256};

    let reviewed = fixture(false);
    let alternative = fixture(true);
    let digest = |dir: &Path| {
        inspect(dir, "site", 3);
        Sha256::digest(fs::read(dir.join("bundle/tinybuilder-plan.json")).unwrap())
    };
    assert_ne!(digest(reviewed.path()), digest(alternative.path()));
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

fn export_patch(dir: &Path, path: &str, expected: i32) {
    let out = Command::new(env!("CARGO_BIN_EXE_tinybuilder"))
        .current_dir(dir)
        .args([
            "laravel-preflight",
            "--bundle",
            "bundle",
            "--project",
            "site",
            "--patch",
            path,
        ])
        .output()
        .unwrap();
    let report = String::from_utf8([out.stdout, out.stderr].concat()).unwrap();
    assert!(!report.contains("PRIVATE_SENTINEL"));
    assert_eq!(out.status.code(), Some(expected), "{report}");
    assert_eq!(report.contains("BLOCKED"), expected == 1);
    assert_eq!(report.contains("REVIEW REQUIRED"), expected == 3);
}

#[test]
fn patch_contains_exact_planner_additions_and_one_route_append() {
    for blade in [false, true] {
        let tmp = fixture(blade);
        let dir = tmp.path();
        let routes = if blade {
            "<?php\n\nuse Illuminate\\Support\\Facades\\Route;\n\nRoute::get('/', function () {\n    return view('welcome');\n});\n"
        } else {
            "<?php\n"
        };
        fs::write(dir.join("site/routes/web.php"), routes).unwrap();
        let before = snapshot(dir);
        export_patch(dir, "notes.patch", 3);
        let patch = dir.join("notes.patch");
        let mut after = snapshot(dir);
        let text = String::from_utf8(after.remove(&patch).unwrap()).unwrap();
        assert_eq!(before, after);
        let plan: serde_json::Value =
            serde_json::from_slice(&fs::read(dir.join("bundle/tinybuilder-plan.json")).unwrap())
                .unwrap();
        let files = plan["files"].as_array().unwrap();
        assert_eq!(text.matches("diff --git ").count(), files.len() + 1);
        assert_eq!(text.matches("new file mode 100644").count(), files.len());
        for file in files {
            let path = file["path"].as_str().unwrap();
            assert!(text.contains(&format!("--- /dev/null\n+++ b/{path}\n")));
            let added = file["content"]
                .as_str()
                .unwrap()
                .lines()
                .map(|s| format!("+{s}\n"))
                .collect::<String>();
            assert!(text.contains(&added));
        }
        let registration = plan["registration"].as_str().unwrap();
        let context = routes
            .lines()
            .map(|line| format!(" {line}\n"))
            .collect::<String>();
        let (old, new) = if blade { (7, 8) } else { (1, 2) };
        assert!(text.ends_with(&format!("--- a/routes/web.php\n+++ b/routes/web.php\n@@ -1,{old} +1,{new} @@\n{context}+{registration}\n")));
        assert_eq!(text.matches(registration).count(), 1);
        export_patch(dir, "notes.patch", 1);
        assert_eq!(fs::read_to_string(patch).unwrap(), text);
    }
}

#[test]
fn patch_refuses_custom_or_ambiguous_routes_and_stale_inputs() {
    let tmp = fixture(true);
    let dir = tmp.path();
    let web = dir.join("site/routes/web.php");
    for body in [
        "<?php\nrequire $dynamic; // PRIVATE_SENTINEL\n",
        "<?php\nrequire __DIR__.'/tinybuilder/notes.php';\n",
        "<?php\n?>\n",
        "<?php\r\n",
        "<?php",
        "\u{feff}<?php\n",
        "<?php\n/*",
        "<?php\nRoute::group([],function () {\n",
        "<?php\n\0",
    ] {
        fs::write(&web, body).unwrap();
        export_patch(dir, "notes.patch", 1);
        assert!(!dir.join("notes.patch").exists());
    }
    fs::write(&web, b"<?php\n\xff").unwrap();
    export_patch(dir, "notes.patch", 1);
    fs::write(&web, "<?php\n").unwrap();
    let collision = dir.join("site").join(MODEL);
    fs::create_dir(collision.parent().unwrap()).unwrap();
    fs::write(&collision, "PRIVATE_SENTINEL").unwrap();
    export_patch(dir, "notes.patch", 1);
    fs::remove_file(collision).unwrap();
    fs::hard_link(&web, dir.join("linked.php")).unwrap();
    export_patch(dir, "notes.patch", 1);
    fs::remove_file(dir.join("linked.php")).unwrap();
    fs::hard_link(dir.join("bundle").join(MODEL), dir.join("linked.php")).unwrap();
    export_patch(dir, "notes.patch", 1);
    fs::remove_file(dir.join("linked.php")).unwrap();
    fs::write(dir.join("bundle").join(MODEL), "PRIVATE_SENTINEL").unwrap();
    export_patch(dir, "notes.patch", 1);
    assert!(!dir.join("notes.patch").exists());
}

#[test]
fn patch_output_cannot_target_inputs_or_existing_links() {
    let tmp = fixture(false);
    let dir = tmp.path();
    fs::write(dir.join("site/routes/web.php"), "<?php\n").unwrap();
    fs::hard_link(dir.join("site/.env"), dir.join("linked.patch")).unwrap();
    let before = snapshot(dir);
    for path in [
        "site/out.patch",
        "bundle/out.patch",
        "site/../out.patch",
        "linked.patch",
        "con.patch",
        "x.patch:stream",
        "bad.php",
    ] {
        export_patch(dir, path, 1);
    }
    assert_eq!(before, snapshot(dir));
    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        symlink(".", dir.join("alias")).unwrap();
        symlink("missing", dir.join("dangling.patch")).unwrap();
        export_patch(dir, "alias/out.patch", 1);
        export_patch(dir, "dangling.patch", 1);
        assert!(!dir.join("out.patch").exists() && !dir.join("missing").exists());
    }
}

#[test]
fn case_only_controller_collision_blocks_patch_without_touching_developer_file() {
    let tmp = fixture(false);
    let dir = tmp.path();
    fs::write(dir.join("site/routes/web.php"), "<?php\n").unwrap();
    let namespace = dir.join("site/app/Http/Controllers/TinyBuilder");
    fs::create_dir(&namespace).unwrap();
    let sentinel = namespace.join("notecontroller.php");
    fs::write(&sentinel, "PRIVATE_SENTINEL").unwrap();

    let before = snapshot(dir);
    export_patch(dir, "notes.patch", 1);
    assert!(!dir.join("notes.patch").exists());
    assert!(inspect(dir, "site", 1)
        .contains("NoteController.php: BLOCKED: case-only destination conflict"));
    assert_eq!(snapshot(dir), before);

    fs::remove_file(sentinel).unwrap();
    inspect(dir, "site", 3);
    export_patch(dir, "notes.patch", 3);
}

#[test]
fn case_only_route_namespace_blocks_even_when_leaf_is_missing() {
    let tmp = fixture(false);
    let dir = tmp.path();
    fs::write(dir.join("site/routes/web.php"), "<?php\n").unwrap();
    fs::create_dir(dir.join("site/routes/TinyBuilder")).unwrap();
    let before = snapshot(dir);
    assert!(inspect(dir, "site", 1)
        .contains("routes/tinybuilder/notes.php: BLOCKED: case-only destination conflict"));
    export_patch(dir, "notes.patch", 1);
    assert_eq!(snapshot(dir), before);

    // Case-sensitive directories can also contain both spellings.
    let exact = dir.join("site/routes/tinybuilder");
    if !exact.try_exists().unwrap() {
        fs::create_dir(exact).unwrap();
        let both = snapshot(dir);
        export_patch(dir, "notes.patch", 1);
        assert_eq!(snapshot(dir), both);
    }
}

#[test]
fn destination_accepts_4096_siblings_but_blocks_the_next_entry() {
    let tmp = fixture(false);
    let dir = tmp.path();
    fs::write(dir.join("site/routes/web.php"), "<?php\n").unwrap();
    let models = dir.join("site/app/Models/TinyBuilder");
    fs::create_dir(&models).unwrap();
    for i in 0..4096 {
        fs::File::create(models.join(format!("PRIVATE_SENTINEL_{i}"))).unwrap();
    }
    let mut expected = snapshot(dir);
    inspect(dir, "site", 3);
    assert_eq!(snapshot(dir), expected);

    let extra = models.join("PRIVATE_SENTINEL_extra");
    fs::write(&extra, "PRIVATE_SENTINEL").unwrap();
    expected.insert(extra, b"PRIVATE_SENTINEL".to_vec());
    let report = inspect(dir, "site", 1);
    assert!(report.contains(&format!(
        "{MODEL}: BLOCKED: destination directory exceeds 4096 entries"
    )));
    export_patch(dir, "notes.patch", 1);
    assert!(!dir.join("notes.patch").exists());
    assert_eq!(snapshot(dir), expected);
}

#[test]
fn custom_composer_layout_prompts_review_without_disclosing_paths_or_blocking() {
    let tmp = fixture(true);
    let dir = tmp.path();
    let composer = dir.join("site/composer.json");
    let warning = "Check Composer autoloading";
    let private_path = "PSR4_ONLY_CANARY_70";
    assert!(inspect(dir, "site", 3).contains(warning));

    for (mapping, needs_review) in [
        (serde_json::json!("app/"), false),
        (serde_json::json!(["src/", "./app"]), false),
        (serde_json::json!("src/"), true),
        (serde_json::json!(["src/", "PRIVATE_SENTINEL/"]), true),
        (serde_json::json!(["src/", private_path]), true),
        (serde_json::json!([private_path, "app/"]), false),
        (serde_json::json!(null), true),
        (serde_json::json!({"path": private_path}), true),
        (serde_json::json!([]), true),
        (serde_json::json!(["app/", null]), true),
        (serde_json::json!([false, "./app/"]), true),
        (serde_json::json!(["app", [private_path]]), true),
        (serde_json::json!(["app/", " "]), true),
        (serde_json::json!(["app/", "bad\u{0}path"]), true),
        (serde_json::json!("app/Models/"), true),
    ] {
        let mut data: serde_json::Value = serde_json::from_str(COMPOSER).unwrap();
        data["autoload"] = serde_json::json!({"psr-4": {"App\\": mapping}});
        fs::write(&composer, data.to_string()).unwrap();
        let before = snapshot(dir);
        let report = inspect(dir, "site", 3);
        assert!(!report.contains(private_path));
        assert_eq!(report.contains(warning), needs_review);
        assert_eq!(snapshot(dir), before);
    }
}
