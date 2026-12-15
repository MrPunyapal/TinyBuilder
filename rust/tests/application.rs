use std::fs;
use tinybuilder::application::{Kind, Session, State, INPUT_BYTES};

fn fixture() -> (tempfile::TempDir, Session) {
    let root = tempfile::tempdir().unwrap();
    let session = Session::open(root.path()).unwrap();
    (root, session)
}

fn last(session: &Session) -> Kind {
    session.history().back().unwrap().kind
}

#[test]
fn explicit_capabilities_only() {
    let (_root, mut session) = fixture();
    assert_eq!(session.state(), State::Idle);
    assert!(session.submit("  \n ").is_none());
    assert_eq!(session.history().len(), 1);
    session.submit("/help");
    let help = session.history().back().unwrap().text.clone();
    for cmd in [
        "/model",
        "/agents",
        "/context",
        "/diff",
        "/approve",
        "/stats",
        "/history",
        "/mcp",
        "/settings",
    ] {
        assert!(help.contains(cmd));
        assert!(session.submit(cmd).is_none());
        assert_eq!(last(&session), Kind::Unavailable);
    }
    for input in [
        "hello",
        "echo test",
        r#"{"name":"read","path":"x"}"#,
        "text\n/quit",
    ] {
        assert!(session.submit(input).is_none());
        assert_eq!(last(&session), Kind::Unavailable);
    }
    for input in [
        "/unknown",
        "/exec whoami",
        "/cat",
        "/cat a\n/quit",
        "/quit now",
        "/HELP",
        "/search \x1b",
        &"a".repeat(INPUT_BYTES + 1),
    ] {
        assert!(session.submit(input).is_none());
        assert_eq!(last(&session), Kind::Error);
        assert_eq!(session.state(), State::Idle);
    }
    session.submit("/status");
    assert!(session.history().back().unwrap().text.contains("no model"));
    session.submit("/project");
    assert_eq!(session.history().back().unwrap().text, session.project());
    session.submit("/clear");
    assert!(session.history().is_empty());
    session.submit("/quit");
    assert_eq!(session.state(), State::Closed);
    assert!(session.submit("/cat foo").is_none());
}

#[test]
fn native_reads_escape_controls_and_recover() {
    let (root, mut session) = fixture();
    let path = root.path().join("sample.rs");
    let content = "fn target_code() {}\x1b]52;c;abc\x07\u{9b}31m\u{202e}\r\n/quit";
    fs::write(&path, content).unwrap();
    for cmd in ["/cat ../outside", "/cat .env", "/cat missing"] {
        let result = session.submit(cmd).unwrap().run();
        session.finish(result);
        assert_eq!(last(&session), Kind::Error);
    }
    for (cmd, label) in [
        ("/cat sample.rs", "sample.rs"),
        ("/search target_code", "sample.rs:1:"),
        ("/inspect sample.rs\nexplain target_code", "lines 1"),
    ] {
        let result = session.submit(cmd).unwrap().run();
        session.finish(result);
        assert_eq!(session.state(), State::Idle);
        assert_eq!(last(&session), Kind::Success);
        let evidence = session
            .history()
            .iter()
            .rev()
            .find(|e| e.kind == Kind::Evidence)
            .unwrap();
        assert!(evidence.text.contains(label) && evidence.text.contains("target_code"));
        assert!(!evidence
            .text
            .contains(['\x1b', '\x07', '\u{9b}', '\u{202e}', '\r']));
        assert!(evidence.text.contains("\\u{1b}"));
    }
    assert_eq!(fs::read_to_string(path).unwrap(), content);
    assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);
}

#[test]
fn cancellation_and_foreign_or_late_results_never_succeed() {
    let (root, mut session) = fixture();
    fs::write(root.path().join("x"), "secret result").unwrap();
    let mut other = Session::open(root.path()).unwrap();
    let job = session.submit("/cat x").unwrap();
    assert_eq!(session.state(), State::Running);
    assert!(session.submit("/search x").is_none());
    session.finish(other.submit("/cat x").unwrap().run());
    assert_eq!(session.state(), State::Running);
    let late = job.run();
    session.cancel();
    assert_eq!(session.state(), State::Cancelling);
    session.finish(late);
    assert_eq!(last(&session), Kind::Cancelled);
    let job = session.submit("/cat x").unwrap();
    session.cancel();
    session.finish(job.run());
    assert_eq!(last(&session), Kind::Cancelled);
    let stale = session.submit("/cat x").unwrap();
    session.worker_failed();
    assert_eq!(last(&session), Kind::Error);
    let final_job = session.submit("/cat x").unwrap();
    session.finish(stale.run());
    assert_eq!(session.state(), State::Running);
    session.submit("/quit");
    session.finish(final_job.run());
    assert_eq!(session.state(), State::Closed);
    assert!(!session
        .history()
        .iter()
        .any(|e| matches!(e.kind, Kind::Evidence | Kind::Success)));
}

#[test]
fn history_limits_cover_small_and_large_multibyte_events() {
    let (root, mut session) = fixture();
    for _ in 0..120 {
        session.submit("/status");
    }
    assert_eq!(session.history().len(), 80);
    fs::write(root.path().join("many"), "語\n".repeat(3000)).unwrap();
    fs::write(root.path().join("long"), "\x1b語".repeat(8192)).unwrap();
    for cmd in ["/cat many", "/cat long", "/cat long", "/cat long"] {
        let done = session.submit(cmd).unwrap().run();
        session.finish(done);
        assert!(session
            .history()
            .iter()
            .any(|e| e.text.contains("[display truncated]")));
        assert!(
            session
                .history()
                .iter()
                .map(|e| e.text.len())
                .sum::<usize>()
                <= 128 * 1024
        );
    }
}

#[test]
fn redirects_are_rejected_before_touching_terminal_or_project() {
    use std::process::Command;
    let cli = env!("CARGO_BIN_EXE_tinybuilder");
    let out = Command::new(cli)
        .args(["tui", "--project", "missing"])
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(out.stdout.is_empty());
    assert!(String::from_utf8_lossy(&out.stderr).contains("interactive stdin and stdout"));
    assert!(!out.stderr.contains(&0x1b));
    for flag in ["--model", "--runtime", "--allow-write", "--allow-exec"] {
        assert!(!Command::new(cli)
            .args(["tui", flag, "anything"])
            .output()
            .unwrap()
            .status
            .success());
    }
    for args in [vec!["--help"], vec!["tui", "--help"]] {
        let out = Command::new(cli).args(args).output().unwrap();
        assert!(out.status.success());
        assert!(String::from_utf8_lossy(&out.stdout).contains("tui"));
    }
}
