//! Explicit terminal adapter. No runtime or action executor is available here.
mod editor;
mod screen;
mod view;

use anyhow::{ensure, Result};
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use editor::Editor;
use std::{
    io::{self, IsTerminal},
    panic,
    path::Path,
    thread,
    time::Duration,
};
use tinybuilder::application::{Completion, Job, Session, State};

pub fn run(path: &Path) -> Result<()> {
    ensure!(
        io::stdin().is_terminal() && io::stdout().is_terminal(),
        "tui requires interactive stdin and stdout. Use read, search or inspect for scripts."
    );
    let session = Session::open(path)?;
    // This subcommand owns the process. Avoid printing panic payloads (which
    // may contain repository data) to a raw terminal, even on worker failure.
    let previous = panic::take_hook();
    panic::set_hook(Box::new(|_| {}));
    let result = panic::catch_unwind(|| interactive(Ui::new(session)));
    panic::set_hook(previous);
    result.unwrap_or_else(|_| {
        Err(anyhow::anyhow!(
            "Terminal session interrupted by an internal error."
        ))
    })
}

struct Ui {
    session: Session,
    editor: Editor,
    notice: Option<&'static str>,
    scroll: usize,
    page: usize,
    rows: view::History,
}

impl Ui {
    fn new(session: Session) -> Self {
        Self {
            session,
            editor: Editor::default(),
            notice: None,
            scroll: 0,
            page: 1,
            rows: view::History::default(),
        }
    }

    fn submit(&mut self, input: &str) -> Option<Job> {
        self.scroll = 0;
        self.rows.invalidate();
        self.session.submit(input)
    }

    fn handle(&mut self, event: Event) -> Option<Job> {
        use KeyCode::*;
        let busy = self.session.state() != State::Idle;
        let key = match event {
            Event::Paste(value) => {
                self.notice = Some("Paste too large");
                if value.len() <= tinybuilder::application::INPUT_BYTES {
                    self.notice = self
                        .editor
                        .insert(&value.replace("\r\n", "\n").replace('\r', "\n"))
                        .err();
                }
                return None;
            }
            Event::Key(key) if key.kind != KeyEventKind::Release => key,
            _ => return None,
        };
        self.notice = None;
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        match key.code {
            Char('c' | 'C') if ctrl && busy => self.session.cancel(),
            Char('c' | 'C') if ctrl => return self.submit("/quit"),
            Esc if busy => self.session.cancel(),
            Esc => {
                self.editor = Editor::default();
                self.scroll = 0;
            }
            PageUp => self.scroll = self.scroll.saturating_add(self.page),
            PageDown => self.scroll = self.scroll.saturating_sub(self.page),
            Up => self.scroll = self.scroll.saturating_add(1),
            Down => self.scroll = self.scroll.saturating_sub(1),
            Left => self.editor.left(),
            Right => self.editor.right(),
            Home => self.editor.cursor = 0,
            End => self.editor.cursor = self.editor.text.len(),
            Backspace => self.editor.delete(true),
            Delete => self.editor.delete(false),
            F(1) if !busy => return self.submit("/help"),
            F(2) => self.notice = self.editor.insert("\n").err(),
            Char('j' | 'J') if ctrl => self.notice = self.editor.insert("\n").err(),
            Enter
                if key
                    .modifiers
                    .intersects(KeyModifiers::SHIFT | KeyModifiers::ALT) =>
            {
                self.notice = self.editor.insert("\n").err();
            }
            Enter if busy && self.editor.text.trim() != "/quit" => {
                self.notice = Some("Busy • Esc cancels")
            }
            Enter => {
                let input = std::mem::take(&mut self.editor);
                return self.submit(&input.text);
            }
            Char(c) if !ctrl && !key.modifiers.contains(KeyModifiers::ALT) => {
                self.notice = self.editor.insert(c.encode_utf8(&mut [0; 4])).err();
            }
            _ => {}
        }
        None
    }
}

fn interactive(mut ui: Ui) -> Result<()> {
    // Drop the screen guard before waiting for a cancelled scan on shutdown.
    thread::scope(|scope| {
        screen::enter()?.run(|| {
            let mut terminal = screen::Display::new(
                ratatui::backend::CrosstermBackend::new(io::stdout()),
                crossterm::terminal::size(),
            )?;
            // One join handle doubles as a one-result mailbox. No worker or timer at idle.
            let mut pending: Option<thread::ScopedJoinHandle<'_, Completion>> = None;
            let mut dirty = true;
            while ui.session.state() != State::Closed {
                if pending.as_ref().is_some_and(|handle| handle.is_finished()) {
                    match pending.take().unwrap().join() {
                        Ok(result) => ui.session.finish(result),
                        Err(_) => ui.session.worker_failed(),
                    }
                    ui.rows.invalidate();
                    ui.scroll = 0;
                    dirty = true;
                }
                if dirty {
                    // Resize events are notifications only. In particular, Windows
                    // can report buffer dimensions instead of the visible window.
                    terminal.draw(crossterm::terminal::size(), |frame| ui.draw(frame))?;
                    dirty = false;
                }
                if pending.is_some() && !event::poll(Duration::from_millis(40))? {
                    continue;
                }
                let event = event::read()?;
                if !matches!(event, Event::Resize(..) | Event::Paste(_) | Event::Key(_)) {
                    continue;
                }
                if let Some(job) = ui.handle(event) {
                    match thread::Builder::new().spawn_scoped(scope, move || job.run()) {
                        Ok(handle) => pending = Some(handle),
                        Err(_) => ui.session.worker_failed(),
                    }
                }
                dirty = true;
            }
            Ok(())
        })
    })
}

#[cfg(test)]
mod tests;
