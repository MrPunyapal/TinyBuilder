use std::{
    fs,
    io::Write,
    path::Path,
    process::{Command, Output, Stdio},
};

const HEAD: &str = "crud\nProjectTask\ntb_project_tasks\nproject-tasks\n2026_12_23_180003\nyes\n";
const FIELDS:&str="title string required 48\ndetails text nullable 200\neffort integer nullable\ncompleted boolean required\nreviewed boolean nullable\ndone\n";

fn guide(dir: &Path, args: &[&str], input: &[u8]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_tinybuilder"))
        .current_dir(dir)
        .arg("laravel-guide")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    child.wait_with_output().unwrap()
}
#[test]
fn guide_limits_unprefixed_table_names_before_export() {
    let dir = tempfile::tempdir().unwrap();
    for len in [47, 48] {
        let table = "t".repeat(len);
        let script = format!("{HEAD}{FIELDS}export\n").replace("tb_project_tasks", &table);
        let out = guide(dir.path(), &["--emit", &table], script.as_bytes());
        assert_eq!(out.status.success(), len == 47);
        assert_eq!(dir.path().join(&table).exists(), len == 47);
        if len == 48 {
            assert!(String::from_utf8(out.stderr)
                .unwrap()
                .contains("Invalid or reserved table name"));
        }
    }
}

#[test]
fn guide_rejects_sqlite_table_and_index_collisions_before_export() {
    let dir = tempfile::tempdir().unwrap();
    for table in ["sqlite", "sqlite_tasks", "sqlite2_tasks"] {
        let script = format!("{HEAD}{FIELDS}export\n").replace("tb_project_tasks", table);
        let out = guide(dir.path(), &["--emit", table], script.as_bytes());
        let accepted = table == "sqlite2_tasks";
        assert_eq!(out.status.success(), accepted);
        assert_eq!(dir.path().join(table).exists(), accepted);
        if !accepted {
            assert!(String::from_utf8(out.stderr)
                .unwrap()
                .contains("Invalid or reserved table name"));
        }
    }
}

#[test]
fn preview_and_corrected_export_match_existing_planner() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let script = format!("{HEAD}{FIELDS}").replace('\n', "\r\n");
    let preview = guide(dir, &[], script.as_bytes());
    assert!(preview.status.success());
    assert_eq!(fs::read_dir(dir).unwrap().count(), 0);
    assert_eq!(preview.stdout.first(), Some(&b'{'));
    let spec: serde_json::Value = serde_json::from_slice(&preview.stdout).unwrap();
    assert_eq!(spec["fields"].as_array().unwrap().len(), 5);
    assert_eq!(spec["web_ui"], true);
    let review = String::from_utf8(preview.stderr).unwrap();
    assert!(review.contains("title string required max 48"));
    assert!(review.contains("| /tinybuilder/project-tasks |"));
    assert!(review.contains("Blade management: /tinybuilder/project-tasks/manage"));
    fs::write(dir.join("spec.json"), &preview.stdout).unwrap();
    let plan = Command::new(env!("CARGO_BIN_EXE_tinybuilder"))
        .current_dir(dir)
        .args(["laravel-plan", "--spec", "spec.json"])
        .output()
        .unwrap();
    assert!(plan.status.success());
    let expected: serde_json::Value = serde_json::from_slice(&plan.stdout).unwrap();
    assert_eq!(expected["spec"], spec);
    let edit = format!("{HEAD}wrong text required\ndone\nedit\nundo\n{FIELDS}export\n");
    let args = ["--emit", "review bundle"];
    let export = guide(dir, &args, edit.as_bytes());
    assert!(export.status.success() && export.stdout.is_empty());
    let bundle = dir.join("review bundle");
    let saved = fs::read(bundle.join("tinybuilder-plan.json")).unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&saved).unwrap(),
        expected
    );
    for file in expected["files"].as_array().unwrap() {
        assert_eq!(
            fs::read(bundle.join(file["path"].as_str().unwrap())).unwrap(),
            file["content"].as_str().unwrap().as_bytes()
        );
    }
    let replace = format!("{HEAD}other boolean required\ndone\nexport\n");
    assert!(!guide(dir, &args, replace.as_bytes()).status.success());
    assert_eq!(
        fs::read(bundle.join("tinybuilder-plan.json")).unwrap(),
        saved
    );
}
#[test]
fn saved_preview_reports_a_bom_without_converting_or_exporting_it() {
    let dir = tempfile::tempdir().unwrap();
    let preview = guide(dir.path(), &[], format!("{HEAD}{FIELDS}").as_bytes());
    assert!(preview.status.success());
    let json = String::from_utf8(preview.stdout).unwrap();
    let plan = |bytes: &[u8]| {
        fs::write(dir.path().join("spec.json"), bytes).unwrap();
        Command::new(env!("CARGO_BIN_EXE_tinybuilder"))
            .current_dir(dir.path())
            .args(["laravel-plan", "--spec", "spec.json", "--emit", "bundle"])
            .output()
            .unwrap()
    };

    // Windows PowerShell 5.1 redirection and common editor encodings.
    let marked = format!("\u{feff}{json}");
    for bytes in [
        marked
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect::<Vec<_>>(),
        marked.encode_utf16().flat_map(u16::to_be_bytes).collect(),
        marked.into_bytes(),
    ] {
        let out = plan(&bytes);
        assert_eq!(out.status.code(), Some(1));
        assert!(out.stdout.is_empty());
        let error = String::from_utf8(out.stderr).unwrap();
        assert!(error.contains("UTF-8 without a BOM"));
        assert!(!error.contains("ProjectTask"));
        assert_eq!(fs::read(dir.path().join("spec.json")).unwrap(), bytes);
        assert!(!dir.path().join("bundle").exists());
    }

    let invalid = plan(b"{");
    assert!(!invalid.status.success());
    let error = String::from_utf8(invalid.stderr).unwrap();
    assert!(error.contains("invalid structured spec") && !error.contains("BOM"));
    assert!(!dir.path().join("bundle").exists());

    assert!(plan(json.as_bytes()).status.success());
    let manifest = fs::read(dir.path().join("bundle/tinybuilder-plan.json")).unwrap();
    let saved: serde_json::Value = serde_json::from_slice(&manifest).unwrap();
    assert_eq!(
        saved["spec"],
        serde_json::from_str::<serde_json::Value>(&json).unwrap()
    );
}

#[test]
fn incomplete_invalid_and_unapproved_never_export() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let valid = format!("{HEAD}{FIELDS}");
    for (scope, reason) in [
        ("relationships", "additional relationships"),
        ("credentials", "credentials"),
        ("other", "scope"),
    ] {
        let out = guide(dir, &["--emit", "new"], format!("{scope}\n").as_bytes());
        assert!(!out.status.success() && out.stdout.is_empty());
        let message = String::from_utf8(out.stderr).unwrap();
        assert!(
            message.contains(&format!("Unsupported: {reason}"))
                || message.contains(&format!("Unsupported {reason}."))
        );
        assert!(!dir.join("new").exists());
    }
    for model in ["View", "REDIRECTRESPONSE", "Lengthawarepaginator"] {
        let script = format!("{valid}export\n").replace("ProjectTask", model);
        let out = guide(dir, &["--emit", "new"], script.as_bytes());
        assert!(!out.status.success() && out.stdout.is_empty());
        assert!(String::from_utf8(out.stderr)
            .unwrap()
            .contains("reserved model name"));
        assert!(!dir.join("new").exists());
    }
    for bad in [
        ":cancel\n",
        "",
        "crud\nUser\n",
        &format!("{HEAD}done\n"),
        &format!("{HEAD}customer_id integer required\ndone\nexport\n"),
        &format!("{HEAD}password string required\ndone\nexport\n"),
        &format!("{HEAD}amount decimal required\n"),
        &format!("{HEAD}title string required 256\n"),
        &format!("{HEAD}x integer required 3\n"),
        &format!("{HEAD}x text nullable\nx text required\n"),
        &format!("{HEAD}x text unknown\n"),
        &format!("{HEAD}{}\n", "x".repeat(130)),
        &valid,
        &format!("{valid}export"),
        &format!("{valid}:cancel\n"),
        &format!("{valid}yes\n"),
        &format!("{valid}export \n"),
    ] {
        let out = guide(dir, &["--emit", "new"], bad.as_bytes());
        assert!(!out.status.success() && out.stdout.is_empty());
        assert!(!dir.join("new").exists());
    }
    for bad in [
        b"\xff\n".as_slice(),
        b"\xff\xfec\0r\0u\0d\0\n\0",
        b"crud\x1b\n",
    ] {
        assert!(!guide(dir, &["--emit", "new"], bad).status.success());
    }
    assert_eq!(fs::read_dir(dir).unwrap().count(), 0);
}
#[test]
fn defaults_are_visible_and_blade_is_optional() {
    let temp = tempfile::tempdir().unwrap();
    let input = format!(
        "{}name string required\nnotes text nullable\ndone\n",
        HEAD.replace("yes\n", "no\n")
    );
    let out = guide(temp.path(), &[], input.as_bytes());
    assert!(out.status.success());
    let spec: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert!(spec.get("web_ui").is_none());
    assert_eq!(spec["fields"][0]["max_length"], 255);
    assert_eq!(spec["fields"][1]["max_length"], 4096);
    let ui = String::from_utf8(out.stderr).unwrap();
    assert!(ui.contains("| /tinybuilder/project-tasks |"));
    assert!(!ui.contains("/manage"));
    assert!(ui.contains("Blade no") && ui.contains("max 4096"));
}

#[test]
fn guide_matches_four_frozen_laravel_bundles() {
    use serde_json::Value;
    use sha2::{Digest, Sha256};
    use std::collections::BTreeMap;

    fn collect(dir: &Path, files: &mut BTreeMap<std::path::PathBuf, Vec<u8>>) {
        for entry in fs::read_dir(dir).unwrap() {
            let entry = entry.unwrap();
            let kind = entry.file_type().unwrap();
            if kind.is_dir() {
                collect(&entry.path(), files);
            } else {
                assert!(kind.is_file());
                files.insert(entry.path(), fs::read(entry.path()).unwrap());
            }
        }
    }

    let evidence = Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/research/evidence");
    let read = |suffix: &str| -> Value {
        let path = evidence.join(format!("tool-first-laravel{suffix}.json"));
        serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
    };
    let pins = read("/expected-bundles");
    let fixtures = pins["fixtures"].as_array().unwrap();
    assert_eq!(fixtures.len(), 2);
    assert_eq!(fixtures[0]["fixture"], "inventory");
    assert_eq!(fixtures[1]["fixture"], "reading");
    // Blade v2 changes only the controller and view. The old ChoreItem
    // run is historical evidence, never an observation of this generator.
    let v2 = read("-blade-v2/expected-bundles");
    assert_eq!(v2["blade_version"], 2);
    for (slug, prior, digest) in [
        ("project-tasks", read("-web/expected-bundle"), "plan_sha256"),
        (
            "chore-items",
            read("-intent/result"),
            "oracle_bundle_sha256",
        ),
    ] {
        let next = &v2["fixtures"][slug];
        assert_eq!(next["previous_plan_sha256"], prior[digest]);
        assert_ne!(next["plan_sha256"], prior[digest]);
        for i in 0..5 {
            let old = &prior["files"][i];
            let new = &next["files"][i];
            assert_eq!(old["path"], new["path"]);
            if matches!(i, 1 | 4) {
                assert_ne!(old["sha256"], new["sha256"]);
            } else {
                assert_eq!(old, new);
            }
        }
    }
    let cases = [
        (read("/inventory"), &fixtures[0], 4, 4),
        (read("/reading"), &fixtures[1], 5, 4),
        (
            read("-web/project-tasks"),
            &v2["fixtures"]["project-tasks"],
            5,
            5,
        ),
        (
            read("-intent/pilot")["expected"].clone(),
            &v2["fixtures"]["chore-items"],
            4,
            5,
        ),
    ];
    for (mut spec, oracle, field_count, file_count) in cases {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let mut input = String::from("crud\n");
        for key in ["model", "table", "slug", "migration"] {
            input.push_str(spec[key].as_str().unwrap());
            input.push('\n');
        }
        input.push_str(if spec["web_ui"] == true {
            "yes\n"
        } else {
            "no\n"
        });
        let fields = spec["fields"].as_array().unwrap();
        assert_eq!(fields.len(), field_count);
        for field in fields {
            let name = field["name"].as_str().unwrap();
            let kind = field["kind"].as_str().unwrap();
            let mode = if field["nullable"].as_bool().unwrap() {
                "nullable"
            } else {
                "required"
            };
            input.push_str(&format!("{name} {kind} {mode}"));
            if let Some(max) = field["max_length"].as_u64() {
                input.push_str(&format!(" {max}"));
            }
            input.push('\n');
        }
        // The planner serializes omitted non-string lengths as explicit nulls.
        for field in spec["fields"].as_array_mut().unwrap() {
            if matches!(field["kind"].as_str(), Some("integer" | "boolean")) {
                assert!(field["max_length"].is_null());
                field["max_length"] = Value::Null;
            }
        }
        input.push_str("done\n");
        let preview = guide(dir, &[], input.as_bytes());
        assert!(preview.status.success(), "{preview:?}");
        assert_eq!(
            serde_json::from_slice::<Value>(&preview.stdout).unwrap(),
            spec
        );
        assert_eq!(fs::read_dir(dir).unwrap().count(), 0);

        input.push_str("export\n");
        let export = guide(dir, &["--emit", "bundle"], input.as_bytes());
        assert!(
            export.status.success() && export.stdout.is_empty(),
            "{export:?}"
        );
        let root = dir.join("bundle");
        let mut files = BTreeMap::new();
        collect(dir, &mut files);
        assert_eq!(files.len(), file_count + 1);
        // Recreate the export from the reviewed preview alone, in another workspace.
        let replay = tempfile::tempdir().unwrap();
        fs::write(replay.path().join("spec.json"), &preview.stdout).unwrap();
        let output = Command::new(env!("CARGO_BIN_EXE_tinybuilder"))
            .current_dir(replay.path())
            .args(["laravel-plan", "--spec", "spec.json", "--emit", "rebuilt"])
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        let rebuilt = replay.path().join("rebuilt");
        let mut actual = BTreeMap::new();
        collect(&rebuilt, &mut actual);
        for (path, bytes) in &files {
            let key = rebuilt.join(path.strip_prefix(&root).unwrap());
            assert_eq!(actual.remove(&key).as_ref(), Some(bytes), "{key:?}");
        }
        assert!(actual.is_empty());

        let raw = files.remove(&root.join("tinybuilder-plan.json")).unwrap();
        let digest = &oracle["plan_sha256"];
        assert_eq!(
            format!("{:x}", Sha256::digest(&raw)),
            *digest,
            "{}",
            spec["model"]
        );
        let plan: Value = serde_json::from_slice(&raw).unwrap();
        assert_eq!(plan["spec"], spec);
        let manifest = plan["files"].as_array().unwrap();
        let expected = oracle["files"].as_array().unwrap();
        assert_eq!(manifest.len(), file_count);
        assert_eq!(expected.len(), file_count);
        for (artifact, pin) in manifest.iter().zip(expected) {
            let path = pin["path"].as_str().unwrap();
            assert_eq!(artifact["path"], path);
            let bytes = files.remove(&root.join(path)).unwrap();
            assert_eq!(pin["bytes"], bytes.len(), "{path}");
            assert_eq!(
                pin["sha256"],
                format!("{:x}", Sha256::digest(&bytes)),
                "{path}"
            );
            assert_eq!(
                artifact["content"].as_str().unwrap().as_bytes(),
                bytes,
                "{path}"
            );
        }
        assert!(files.is_empty());
    }
}
