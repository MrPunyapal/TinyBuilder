use std::{fs,process::Command};
fn cli()->Command {Command::new(env!("CARGO_BIN_EXE_tinybuilder"))}
#[test]
fn release_version_matches_canonical_source(){
    let result=cli().arg("--version").output().unwrap();
    assert!(result.status.success());
    assert_eq!(String::from_utf8_lossy(&result.stdout).trim(),
        format!("tinybuilder {}",include_str!("../PRODUCT_VERSION").trim()));
}
#[test]
fn normal_cli_does_not_expose_mutation_or_exec(){
    let result=cli().arg("--help").output().unwrap();
    assert!(result.status.success());
    let help=String::from_utf8_lossy(&result.stdout);
    for unsupported in ["create","exec","--allow-write","--propose","mcp"]{
        assert!(!help.contains(unsupported),"{unsupported} exposed");
    }
    for args in [vec!["create","new.rs"],vec!["exec","anything"],vec!["mcp"],
        vec!["chat","test","--allow-write"],vec!["grounded","test","--propose"]]{
        let result=cli().args(args).output().unwrap();
        assert!(!result.status.success());
    }
    let help=cli().args(["chat","--help"]).output().unwrap();
    assert!(!String::from_utf8_lossy(&help.stdout).contains("--allow-write"));
}
#[test]
fn inspect_deep_source_without_writes_or_model(){
    let dir=tempfile::tempdir().unwrap();
    let path=dir.path().join("deep.rs");
    let body=format!("{}fn target_symbol() {{}}\n","// filler\n".repeat(3000));
    fs::write(&path,&body).unwrap();
    let result=cli().args(["inspect","Explain target_symbol","--project"])
        .arg(dir.path()).output().unwrap();
    assert!(result.status.success());
    assert!(String::from_utf8_lossy(&result.stdout).contains("fn target_symbol"));
    assert_eq!(fs::read_to_string(path).unwrap(),body);
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(),1);
}

#[test]
fn interactive_first_launch_works_without_runtime_or_model() {
    use std::io::Write;
    use std::process::Stdio;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("probe.txt");
    fs::write(&path, "model-free-marker\n").unwrap();
    let mut child = cli().args(["app", "--project"]).arg(dir.path())
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(
        b"\n/cat probe.txt\n/search model-free-marker\n/inspect probe.txt\n/ask Explain this\n/model\n\n/quit\n"
    ).unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "{:?}", output);
    let out = String::from_utf8_lossy(&output.stdout);
    assert!(out.contains("Model-free mode"));
    assert!(out.contains("File read verified: probe.txt"));
    assert!(out.contains("probe.txt:1: model-free-marker"));
    assert!(out.contains("Deterministic source selection"));
    assert!(out.contains("No model loaded"));
    assert_eq!(fs::read_to_string(path).unwrap(), "model-free-marker\n");
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[test]
fn source_display_normalizes_crlf_but_escapes_other_controls() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("probe.txt");
    let original = b"first\r\nsecond\rhidden\x1b[2J\r\n";
    fs::write(&path, original).unwrap();
    for verb in ["read", "inspect"] {
        let output = cli().args([verb, "probe.txt", "--project"]).arg(dir.path()).output().unwrap();
        assert!(output.status.success());
        let out = String::from_utf8(output.stdout).unwrap();
        assert!(out.contains("| first\n| second\\u{d}hidden\\u{1b}[2J\n"), "{out:?}");
        assert!(!out.contains('\x1b'));
    }
    assert_eq!(fs::read(path).unwrap(), original);
}

#[test]
fn doctor_distinguishes_project_only_from_runtime_checks() {
    let dir = tempfile::tempdir().unwrap();
    let doctor = || {
        let mut cmd = cli();
        cmd.args(["doctor", "--project"]).arg(dir.path());
        cmd
    };
    let project = doctor().output().unwrap();
    assert!(project.status.success());
    let text = String::from_utf8(project.stdout).unwrap();
    assert!(text.contains("Runtime not checked") && text.contains("No model or server started"));
    let missing = doctor().arg("--runtime").arg(dir.path()).output().unwrap();
    assert!(!missing.status.success());
    assert!(String::from_utf8_lossy(&missing.stderr).contains("Runtime inventory check failed"));
    let relative = doctor().args(["--runtime", "runtime"]).output().unwrap();
    assert!(!relative.status.success());
    assert!(String::from_utf8_lossy(&relative.stderr).contains("absolute trusted directory"));
}

#[test]
fn laravel_plan_preview_and_exclusive_export_require_no_runtime_or_model() {
    let dir=tempfile::tempdir().unwrap();
    let spec=dir.path().join("spec.json");
    let project=dir.path().join("existing-app");
    fs::create_dir(&project).unwrap();
    let marker=project.join("keep.php");
    fs::write(&marker,"unchanged").unwrap();
    fs::write(&spec,r#"{"schema":1,"model":"CliWidget","table":"cli_widgets","slug":"cli-widgets","migration":"2026_12_23_180005","web_ui":true,"fields":[{"name":"label","kind":"string","nullable":false,"max_length":32}]}"#).unwrap();
    let output=cli().current_dir(&project).args(["laravel-plan","--spec"]).arg(&spec).output().unwrap();
    assert!(output.status.success(),"{:?}",output);
    let plan:serde_json::Value=serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(plan["kind"],"laravel_crud_plan");
    assert_eq!(plan["files"].as_array().unwrap().len(),5);
    assert_eq!(fs::read_dir(&project).unwrap().count(),1);
    let bundle=dir.path().join("new-bundle");
    let run=||cli().current_dir(&project).args(["laravel-plan","--spec"]).arg(&spec).arg("--emit").arg(&bundle).output().unwrap();
    assert!(run().status.success());
    let manifest=fs::read(bundle.join("tinybuilder-plan.json")).unwrap();
    assert_eq!(serde_json::from_slice::<serde_json::Value>(&manifest).unwrap(),plan);
    assert!(!run().status.success());
    assert_eq!(fs::read(bundle.join("tinybuilder-plan.json")).unwrap(),manifest);
    assert_eq!(fs::read_to_string(&marker).unwrap(),"unchanged");
    assert_eq!(fs::read_dir(&project).unwrap().count(),1);
    let prohibited=cli().args(["laravel-plan","--spec"]).arg(&spec).arg("--emit").arg(&project).output().unwrap();
    assert!(!prohibited.status.success());
    assert_eq!(fs::read_to_string(&marker).unwrap(),"unchanged");
    assert_eq!(fs::read_dir(&project).unwrap().count(),1);
}


#[test]
fn laravel_intent_prepares_request_and_reviews_scripted_response_without_model() {
    let d=tempfile::tempdir().unwrap();
    let p=d.path().join("existing-app");
    fs::create_dir(&p).unwrap();
    let keep=p.join("keep.php");fs::write(&keep,"unchanged").unwrap();
    let prompt="Build private notes with a required title and Blade management";
    let migration="2026_12_23_180006";
    let invoke=||{
        let mut c=cli();c.current_dir(&p).args(["laravel-intent","--prompt",prompt,"--migration",migration]);c
    };
    let request=invoke().output().unwrap();
    assert!(request.status.success(),"{request:?}");
    let payload:serde_json::Value=serde_json::from_slice(&request.stdout).unwrap();
    assert_eq!(payload["messages"][1]["content"],prompt);
    assert_eq!(payload["max_tokens"],1024);
    let response=d.path().join("completion.json");
    let content=r#"{"model":"Note","table":"notes","slug":"notes","web_ui":true,"fields":[{"name":"title","kind":"string","nullable":false,"max_length":80}]}"#;
    let mut envelope=serde_json::json!({"choices":[{"finish_reason":"stop","message":{"role":"assistant","content":content}}]});
    fs::write(&response,serde_json::to_vec(&envelope).unwrap()).unwrap();
    let spec=invoke().arg("--response").arg(&response).output().unwrap();
    assert!(spec.status.success(),"{spec:?}");
    let v:serde_json::Value=serde_json::from_slice(&spec.stdout).unwrap();
    assert_eq!(v["migration"],migration);
    assert_eq!(v["model"],"Note");
    assert_eq!(v["schema"],1);
    assert_eq!(v["fields"][0]["max_length"],80);
    let review=d.path().join("review-spec.json");
    fs::write(&review,&spec.stdout).unwrap();
    let plan=cli().current_dir(&p).args(["laravel-plan","--spec"]).arg(&review).output().unwrap();
    assert!(plan.status.success());
    assert_eq!(serde_json::from_slice::<serde_json::Value>(&plan.stdout).unwrap()["files"].as_array().unwrap().len(),5);
    envelope["choices"][0]["finish_reason"]=serde_json::json!("length");
    fs::write(&response,serde_json::to_vec(&envelope).unwrap()).unwrap();
    let rejected=invoke().arg("--response").arg(&response).output().unwrap();
    assert!(!rejected.status.success());
    assert!(rejected.stdout.is_empty());
    let rejected=invoke().arg("--response").arg(&response).arg("--emit").arg(d.path().join("forbidden")).output().unwrap();
    assert!(!rejected.status.success());
    assert!(!d.path().join("forbidden").exists());
    assert_eq!(fs::read_dir(&p).unwrap().count(),1);
    assert_eq!(fs::read_to_string(keep).unwrap(),"unchanged");
}

#[test]
fn laravel_build_requires_explicit_local_consent_and_never_overwrites() {
    let d=tempfile::tempdir().unwrap();
    let marker=d.path().join("keep.php");
    fs::write(&marker,"unchanged").unwrap();
    let missing=d.path().join("missing-runtime");
    let model=d.path().join("missing.gguf");
    let run=||{
        let mut cmd=cli();
        cmd.current_dir(d.path())
            .args(["laravel-build","--prompt","Private notes with title","--migration","2026_12_23_193001","--runtime"]).arg(&missing).arg("--model").arg(&model);
        cmd
    };
    let result=run().output().unwrap();
    assert!(!result.status.success());
    let err=String::from_utf8_lossy(&result.stderr);
    if cfg!(windows) {assert!(err.contains("--confirm-local"),"{err}");}
    else {assert!(err.contains("Windows-only"),"{err}");}
    let result=run().arg("--confirm-local").arg("--emit").arg(d.path()).output().unwrap();
    assert!(!result.status.success());
    assert_eq!(fs::read_dir(d.path()).unwrap().count(),1);
    assert_eq!(fs::read_to_string(marker).unwrap(),"unchanged");
}
