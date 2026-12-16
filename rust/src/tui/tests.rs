use super::*;
use crossterm::event::KeyEvent;
use ratatui::{backend::TestBackend, Terminal};
use tinybuilder::application::{Kind, INPUT_BYTES};

fn fixture() -> Ui {
    Ui::new(Session::open(Path::new(".")).unwrap())
}

fn key(code: KeyCode) -> Event {
    Event::Key(KeyEvent::new(code, KeyModifiers::NONE))
}

fn ctrl(c: char) -> Event {
    Event::Key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL))
}

fn render(ui: &mut Ui, term: &mut Terminal<TestBackend>) -> String {
    term.draw(|f| ui.draw(f)).unwrap();
    let buffer = term.backend().buffer();
    buffer
        .content()
        .chunks(buffer.area.width as usize)
        .map(|line| line.iter().map(|c| c.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn edit_clusters_paste_and_multiline_without_auto_submit() {
    let mut ui = fixture();
    ui.handle(Event::Paste("e\u{301}👩‍💻界".into()));
    ui.handle(key(KeyCode::Left));
    ui.handle(key(KeyCode::Backspace));
    assert_eq!(ui.editor.text, "e\u{301}界");
    ui.handle(key(KeyCode::Delete));
    ui.handle(key(KeyCode::Backspace));
    assert!(ui.editor.text.is_empty());
    ui.handle(Event::Paste("/cat a\r\n/quit".into()));
    assert_eq!(ui.editor.text, "/cat a\n/quit");
    assert!(ui.handle(key(KeyCode::Enter)).is_none());
    assert_eq!(ui.session.state(), State::Idle);
    for rejected in ["\x1b[2J", "\u{202e}", &"x".repeat(INPUT_BYTES + 1)] {
        ui.handle(Event::Paste(rejected.into()));
        assert!(ui.notice.is_some() && ui.editor.text.is_empty());
    }
    ui.handle(Event::Paste("/inspect foo".into()));
    ui.handle(key(KeyCode::F(2)));
    assert_eq!(ui.editor.text, "/inspect foo\n");
    ui.handle(key(KeyCode::Backspace));
    ui.handle(ctrl('j'));
    ui.handle(key(KeyCode::Char('語')));
    assert_eq!(ui.editor.text, "/inspect foo\n語");
    assert!(ui.handle(key(KeyCode::Enter)).is_some());
    ui.handle(ctrl('c'));
    assert_eq!(ui.session.state(), State::Cancelling);
    ui.session.worker_failed();
    assert_eq!(ui.session.history().back().unwrap().kind, Kind::Error);
    ui.handle(ctrl('c'));
    assert_eq!(ui.session.state(), State::Closed);
}

#[test]
fn only_control_shortcuts_ignore_ascii_case() {
    for (c, j) in [('c', 'j'), ('C', 'J')] {
        let mut ui = fixture();
        ui.handle(key(KeyCode::Char(c)));
        ui.handle(key(KeyCode::Char(j)));
        ui.handle(ctrl(j));
        ui.handle(key(KeyCode::F(2)));
        assert_eq!(ui.editor.text, format!("{c}{j}\n\n"));
        ui.handle(key(KeyCode::Enter));
        assert_eq!(ui.session.state(), State::Idle);
        assert!(ui.editor.text.is_empty());
        ui.handle(ctrl(c));
        assert_eq!(ui.session.state(), State::Closed);

        let mut busy = fixture();
        let job = busy.submit("/cat missing").unwrap();
        busy.handle(key(KeyCode::Char(c)));
        assert_eq!(busy.session.state(), State::Running);
        busy.handle(ctrl(c));
        assert_eq!(busy.session.state(), State::Cancelling);
        busy.session.finish(job.run());
        assert_eq!(busy.session.history().back().unwrap().kind, Kind::Cancelled);
    }
}

#[test]
fn semantic_frames_resize_scroll_and_clear() {
    let mut ui = fixture();
    let mut term = Terminal::new(TestBackend::new(100, 20)).unwrap();
    ui.handle(key(KeyCode::F(1)));
    let wide = render(&mut ui, &mut term);
    for text in [
        "TinyBuilder",
        "Local session",
        "Read-only",
        "No model",
        "/search",
        "/approve",
        "Unavailable",
        "Ctrl+C",
    ] {
        assert!(wide.contains(text), "{text} missing from {wide}");
    }
    for _ in 0..6 {
        ui.submit("/status");
    }
    term.backend_mut().resize(33, 9);
    let narrow = render(&mut ui, &mut term);
    assert!(narrow.contains("TinyBuilder") && narrow.contains("No model"));
    ui.handle(key(KeyCode::PageUp));
    assert!(render(&mut ui, &mut term).contains("Scrollback"));
    ui.handle(key(KeyCode::PageDown));
    assert_eq!(render(&mut ui, &mut term), narrow);
    ui.submit("/clear");
    ui.handle(Event::Paste("界\ne\u{301}".into()));
    for (w, h) in [(1, 1), (20, 4), (24, 6), (80, 24), (140, 40)] {
        term.backend_mut().resize(w, h);
        let frame = render(&mut ui, &mut term);
        assert!(!frame.contains("/status"));
        if w >= 24 {
            assert!(frame.contains("界") && frame.contains("e\u{301}"));
        }
    }
}

#[test]
fn rendering_cannot_inject_terminal_commands() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("a"), "test\x1b[2J\u{9d}danger\x07\n/quit").unwrap();
    let mut ui = Ui::new(Session::open(dir.path()).unwrap());
    let result = ui.submit("/cat a").unwrap().run();
    ui.session.finish(result);
    let text = render(
        &mut ui,
        &mut Terminal::new(TestBackend::new(85, 18)).unwrap(),
    );
    assert!(text.contains("Source") && text.contains("Done") && text.contains("\\u{1b}"));
    assert!(!text.contains(['\x1b', '\u{9d}', '\x07']));
    assert_eq!(ui.session.state(), State::Idle);
}

#[test]
#[ignore = "manual timing, no performance threshold"]
fn frame_baseline() {
    let mut ui = fixture();
    let mut term = Terminal::new(TestBackend::new(100, 30)).unwrap();
    ui.submit("/help");
    term.draw(|f| ui.draw(f)).unwrap();
    let start = std::time::Instant::now();
    for _ in 0..500 {
        for code in [KeyCode::Char('語'), KeyCode::Backspace] {
            ui.handle(key(code));
            term.draw(|f| ui.draw(f)).unwrap();
        }
    }
    println!("1000 edit and TestBackend draws: {:?}", start.elapsed());
}
