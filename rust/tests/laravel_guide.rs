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
    assert!(String::from_utf8(preview.stderr)
        .unwrap()
        .contains("title string required max 48"));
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
    assert!(ui.contains("Blade no") && ui.contains("max 4096"));
}
