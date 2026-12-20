//! CI-only, repository-authored PHP controls. No candidate input, user
//! repository, model, guest adapter or configurable command line.
use anyhow::{ensure, Context, Result};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

fn sha(data: &[u8]) -> String {
    format!("{:x}", Sha256::digest(data))
}
fn fixtures() -> Result<(Value, Value)> {
    let bridges = include_str!("data/bridges.json").replace("\r\n", "\n");
    let routes = include_str!("data/routes.json").replace("\r\n", "\n");
    ensure!(
        sha(bridges.as_bytes())
            == "36110dc30381b2398c6d49157449a1fc77be54e290d46bc9e66d1feddceb8eea",
        "Trusted bridge fixtures changed"
    );
    ensure!(
        sha(routes.as_bytes())
            == "c99e781397c0d6ec46fdafab893524402ba244bf302a7eabdfd857899353ccf9",
        "Trusted route fixtures changed"
    );
    Ok((
        serde_json::from_str(&bridges)?,
        serde_json::from_str(&routes)?,
    ))
}

fn string(value: &Value) -> Result<&str> {
    value.as_str().context("Expected fixture string")
}

#[test]
fn reviewed_control_denominators() -> Result<()> {
    let (data, routes) = fixtures()?;
    let mut counts = [0; 3];
    let tasks = data["tasks"].as_object().unwrap();
    assert_eq!(tasks.len(), 13);
    for (name, spec) in tasks {
        let group = if name == "route_validation" {
            2
        } else {
            usize::from(spec["framework"] == true)
        };
        counts[group] += spec["probes"].as_array().unwrap().len();
        for key in ["baseline", "reference", "wrong"] {
            assert!(spec["variants"][key].is_object());
        }
    }
    assert_eq!(counts, [72, 15, 9]);
    for key in ["parameter", "validation"] {
        assert_ne!(routes[key]["bad"], routes[key]["fixed"]);
        assert!(string(&routes[key]["hidden"])?.contains("MARKER"));
    }
    Ok(())
}

fn hosted_fixture(name: &str) -> Result<PathBuf> {
    ensure!(
        cfg!(target_os = "linux")
            && env::var("GITHUB_ACTIONS")? == "true"
            && env::var("RUNNER_ENVIRONMENT")? == "github-hosted",
        "Hosted Linux fixture required"
    );
    let temp = PathBuf::from(env::var("RUNNER_TEMP")?).canonicalize()?;
    let dir = temp.join(name);
    ensure!(
        dir.is_dir()
            && dir.canonicalize()? == dir
            && dir
                .to_string_lossy()
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"/._-".contains(&b)),
        "Invalid framework directory"
    );
    Ok(dir)
}

fn observe(
    framework: Option<&Path>,
    bridge: &str,
    files: &serde_json::Map<String, Value>,
    request: &Value,
) -> Result<Value> {
    let fixture = tempfile::tempdir()?;
    let root = fixture.path();
    for (name, body) in files {
        ensure!(
            name.split('/').all(|s| !matches!(s, "" | "." | "..")) && !name.contains(['\\', ':']),
            "Unsafe path"
        );
        let path = root.join(name);
        fs::create_dir_all(path.parent().unwrap())?;
        fs::File::create_new(path)?.write_all(string(body)?.as_bytes())?;
    }
    let mut bridge = bridge.replace("'/fixture/", "__DIR__ . '/");
    let mut cmd = Command::new("timeout");
    cmd.args(["5", "php"]);
    if let Some(app) = framework {
        bridge = bridge.replace("/tinybuilder/laravel/", &format!("{}/", app.display()));
        cmd.args(["-d", "opcache.enable_cli=0"]);
    } else {
        cmd.arg("-n");
    }
    fs::write(root.join("probe_entry.php"), bridge)?;
    let entry = include_str!("../../benchmarks/contained_php_probe.php")
        .replace("'/fixture/", "__DIR__ . '/");
    fs::write(root.join("probe.php"), entry)?;
    let mut child = cmd
        .arg("probe.php")
        .current_dir(root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    serde_json::to_writer(child.stdin.take().unwrap(), request)?;
    let output = child.wait_with_output()?;
    ensure!(output.status.success(), "Trusted probe execution failed");
    Ok(serde_json::from_slice(&output.stdout)?)
}

#[test]
#[ignore = "Only on a hosted runner with the pinned trusted Laravel fixture"]
fn trusted_bridges() -> Result<()> {
    let app = hosted_fixture("tinybuilder-trusted-laravel")?;
    let (data, _) = fixtures()?;
    let lock = sha(&fs::read(app.join("composer.lock"))?);
    for (name, spec) in data["tasks"].as_object().unwrap() {
        let framework = (spec["framework"] == true).then_some(app.as_path());
        let bridge = string(&spec["bridge"])?;
        let probes = spec["probes"].as_array().unwrap();
        for (variant, changes) in spec["variants"].as_object().unwrap() {
            if framework.is_some() {
                let identity = observe(
                    framework,
                    string(&data["framework_check"])?,
                    &serde_json::Map::new(),
                    &json!({}),
                )?;
                ensure!(
                    identity
                        == json!({"lock_sha256":lock,"version":data["version"],"sqlite":true,"validator":true,"response":true}),
                    "Framework preflight failed"
                );
            }
            if name == "route_validation" {
                let reference = spec["variants"]["reference"].as_object().unwrap();
                for i in [0, 5, 7, 8] {
                    ensure!(
                        observe(framework, bridge, reference, &probes[i]["request"])?
                            == probes[i]["expected"],
                        "HTTP kernel control failed"
                    );
                }
            }
            let mut failures = Vec::new();
            for probe in probes {
                let mut files = spec["trusted"].as_object().unwrap().clone();
                files.extend(changes.as_object().unwrap().clone());
                if probe["phase"] == "policy_mutation" {
                    files.extend(spec["policy"].as_object().unwrap().clone());
                }
                let result = observe(framework, bridge, &files, &probe["request"])?;
                if result != probe["expected"] {
                    failures.push(string(&probe["phase"])?);
                }
            }
            ensure!(
                failures.is_empty() == (variant == "reference"),
                "Unexpected {name}/{variant} result"
            );
            if variant == "hardcoded" {
                ensure!(
                    !failures.contains(&"behavior") && failures.contains(&"policy_mutation"),
                    "Policy witness lost"
                );
            }
        }
    }
    Ok(())
}

fn git(dir: &Path, args: &[&str]) -> Result<String> {
    let out = Command::new("git").current_dir(dir).args(args).output()?;
    ensure!(out.status.success(), "Git fixture operation failed");
    Ok(String::from_utf8(out.stdout)?.trim().into())
}

fn artisan(root: &Path, args: &[&str], expected: i32) -> Result<Vec<u8>> {
    let out = Command::new("timeout")
        .args(["180", "php", "artisan"])
        .args(args)
        .current_dir(root)
        .output()?;
    ensure!(
        out.status.code() == Some(expected),
        "Unexpected artisan result for {args:?}"
    );
    Ok(out.stdout)
}

fn route_control(root: &Path, class: &str, spec: &Value) -> Result<()> {
    for name in [
        "routes",
        "routes/web.php",
        "tests",
        "tests/Feature",
        ".env.example",
        "artisan",
        "bootstrap",
        "bootstrap/app.php",
    ] {
        ensure!(!root.join(name).is_symlink(), "Linked fixture");
    }
    let env = root.join(".env");
    fs::File::create_new(&env)?.write_all(&fs::read(root.join(".env.example"))?)?;
    artisan(root, &["key:generate", "--no-interaction"], 0)?;
    let protected = fs::read(&env)?;
    artisan(root, &["test"], 0)?;
    let route = root.join("routes/web.php");
    let original = fs::read_to_string(&route)?;
    ensure!(
        !original.contains("/health")
            && !original.contains("tinybuilder/items")
            && !original.contains("tinybuilder/contact"),
        "Expected pristine routes"
    );
    let marker = &sha(root.as_os_str().as_encoded_bytes())[..32];
    let slug = format!("tinybuilder-preserve-{}", &marker[..12]);
    let sibling =
        format!("\nRoute::get('/{slug}', fn () => response()->json(['marker' => '{marker}']));\n");
    let seed = format!("{original}{}{sibling}", string(&spec["bad"])?);
    let fixed = format!("{original}{}{sibling}", string(&spec["fixed"])?);
    let visible = format!("TinyBuilder{class}RegressionTest");
    let hidden = format!("TinyBuilder{class}HiddenTest");
    let feature = root.join("tests/Feature");
    let hidden_path = feature.join(format!("{hidden}.php"));
    let test = string(&spec["hidden"])?
        .replace("SLUG", &slug)
        .replace("MARKER", marker);
    fs::File::create_new(feature.join(format!("{visible}.php")))?
        .write_all(string(&spec["visible"])?.as_bytes())?;
    fs::write(&route, &seed)?;
    fs::File::create_new(&hidden_path)?.write_all(test.as_bytes())?;
    artisan(root, &["test", &format!("--filter={hidden}")], 1)?;
    fs::remove_file(&hidden_path)?;
    let filter = format!("--filter={visible}");
    artisan(root, &["test", &filter], 1)?;
    fs::write(&route, fixed)?;
    fs::File::create_new(&hidden_path)?.write_all(test.as_bytes())?;
    artisan(root, &["test"], 0)?;
    let uri = string(&spec["uri"])?;
    let verb = string(&spec["verb"])?;
    let routes: Vec<Value> = serde_json::from_slice(&artisan(
        root,
        &["route:list", &format!("--path={uri}"), "--json"],
        0,
    )?)?;
    ensure!(
        routes.iter().any(|r| r["uri"] == uri
            && r["method"]
                .as_str()
                .is_some_and(|v| v.split('|').any(|m| m == verb))),
        "Reference route missing"
    );
    fs::write(&route, seed)?;
    fs::remove_file(hidden_path)?;
    artisan(root, &["test", &filter], 1)?;
    ensure!(
        env.symlink_metadata()?.is_file() && fs::read(env)? == protected,
        "Environment changed"
    );
    Ok(())
}

#[test]
#[ignore = "Manual hosted Laravel reference controls only"]
fn trusted_routes() -> Result<()> {
    let base = hosted_fixture("laravel-reference")?;
    let (_, routes) = fixtures()?;
    for file in [
        ".tinybuilder-disposable",
        "composer.lock",
        "vendor/autoload.php",
        "artisan",
        ".env.example",
        "routes/web.php",
        "bootstrap/app.php",
    ] {
        ensure!(
            base.join(file).symlink_metadata()?.is_file(),
            "Missing or linked baseline file"
        );
    }
    for name in [
        "vendor",
        ".env",
        "routes",
        "bootstrap",
        "tests",
        "tests/Feature",
    ] {
        ensure!(!base.join(name).is_symlink(), "Linked baseline path");
    }
    ensure!(
        Path::new(&git(&base, &["rev-parse", "--show-toplevel"])?) == base
            && git(&base, &["status", "--porcelain"])?.is_empty(),
        "Expected clean disposable repository"
    );
    let head = git(&base, &["rev-parse", "HEAD"])?;
    ensure!(head.len() == 40, "Expected full revision");
    let lock = sha(&fs::read(base.join("composer.lock"))?);
    for (key, class) in [("validation", "Validation"), ("parameter", "Parameter")] {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path().join("worktree");
        let path = root.to_str().context("Fixture path")?;
        ensure!(
            !root.starts_with(&base) && !base.starts_with(&root),
            "Overlapping paths"
        );
        git(&base, &["worktree", "add", "--detach", path, &head])?;
        let result = (|| -> Result<()> {
            ensure!(
                !root.join("vendor").try_exists()? && !root.join("vendor").is_symlink(),
                "Tracked vendor"
            );
            ensure!(
                Command::new("cp")
                    .args(["-R", "--"])
                    .arg(base.join("vendor"))
                    .arg(root.join("vendor"))
                    .status()?
                    .success(),
                "Vendor copy failed"
            );
            route_control(&root, class, &routes[key])
        })();
        git(&base, &["worktree", "remove", "--force", path])?;
        result?;
        println!("{key} reference passed, hidden and visible negative exits 1, baseline {head}, lock {lock}");
    }
    Ok(())
}
