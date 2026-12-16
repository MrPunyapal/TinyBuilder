use super::Ui;
use ratatui::{
    layout::Rect,
    style::Stylize,
    text::{Line, Span},
    Frame,
};
use tinybuilder::application::{Kind, Session, State};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

/// Use the same cluster boundaries for wrapping, cursor placement and editing.
fn wrap(text: &str, width: usize, cursor: usize) -> (Vec<&str>, (usize, usize)) {
    let mut lines = vec![];
    let (mut start, mut col) = (0, 0);
    let mut pos = (0, 0);
    for (i, cluster) in text.grapheme_indices(true) {
        let cells = if cluster == "\n" { 0 } else { cluster.width() };
        if col + cells > width {
            lines.push(&text[start..i]);
            start = i;
            col = 0;
        }
        if i == cursor {
            pos = (col, lines.len());
        }
        if cluster == "\n" {
            lines.push(&text[start..i]);
            start = i + 1;
            col = 0;
        } else {
            col += cells;
        }
    }
    if cursor == text.len() {
        pos = (col, lines.len());
    }
    lines.push(&text[start..]);
    (lines, pos)
}

fn label(kind: Kind) -> Span<'static> {
    match kind {
        Kind::User => "You".bold(),
        Kind::Info => "Local".cyan(),
        Kind::Tool => "Tool".cyan(),
        Kind::Evidence => "Source".cyan(),
        Kind::Success => "Done".green(),
        Kind::Error => "Error".red().bold(),
        Kind::Cancelled => "Stopped".yellow(),
        Kind::Unavailable => "Offline".yellow(),
    }
}

#[derive(Default)]
pub(super) struct History {
    width: usize,
    lines: Vec<Line<'static>>,
}

impl History {
    pub fn invalidate(&mut self) {
        self.width = 0;
    }

    fn layout(&mut self, session: &Session, width: usize) {
        if self.width == width {
            return;
        }
        self.lines.clear();
        for event in session.history() {
            for (i, row) in wrap(&event.text, width - 9, usize::MAX)
                .0
                .into_iter()
                .enumerate()
            {
                let tag = if i == 0 {
                    label(event.kind)
                } else {
                    "|".into()
                };
                let pad = " ".repeat(9 - tag.width());
                self.lines
                    .push(Line::from(vec![tag, pad.into(), row.to_owned().into()]));
            }
        }
        self.width = width;
    }
}

impl Ui {
    pub(super) fn draw(&mut self, frame: &mut Frame) {
        let area = frame.area();
        let (w, h) = (area.width as usize, area.height as usize);
        if w < 24 || h < 6 {
            frame.render_widget("Resize to 24x6 • Ctrl+C", area);
            return;
        }
        let row = |y| Rect::new(0, y as u16, w as u16, 1);
        let wide = w >= 64;
        let header = if wide {
            " TinyBuilder   /   Local session   •   Read-only   •   No model "
        } else {
            " TinyBuilder • No model "
        };
        frame.render_widget(header.bold().reversed(), row(0));
        // Keep the project name visible even when the canonical root is long.
        let root = self.session.project();
        let name = root
            .rsplit(['/', '\\'])
            .next()
            .filter(|s| !s.is_empty())
            .unwrap_or(root);
        let project = if root.width() + 10 <= w { root } else { name };
        frame.render_widget(
            Line::from(vec![" Project  ".cyan(), project.into()]),
            row(1),
        );

        let (input, (x, y)) = wrap(&self.editor.text, w - 4, self.editor.cursor);
        let height = input.len().min((h / 3).min(5));
        let first = (y + 1).saturating_sub(height);
        let top = h - height - 1;
        self.page = top - 3;
        self.rows.layout(&self.session, w);
        let lines = &self.rows.lines;
        self.scroll = self.scroll.min(lines.len().saturating_sub(self.page));
        let end = lines.len() - self.scroll;
        let start = end.saturating_sub(self.page);
        for (i, line) in lines[start..end].iter().enumerate() {
            frame.render_widget(line, row(i + 2));
        }

        let state = match self.session.state() {
            State::Running => "Inspecting • Esc cancels",
            State::Cancelling => "Cancelling • waiting for scan",
            _ if self.scroll > 0 => "Scrollback • PgDn",
            _ if wide => "Ready • runtime off",
            _ => "Read-only",
        };
        let status = self.notice.unwrap_or(state);
        let rule = "─".repeat(w.saturating_sub(status.width() + 1));
        frame.render_widget(format!("{rule} {status}").cyan(), row(top - 1));
        for (i, line) in input.iter().skip(first).take(height).enumerate() {
            let prompt = if i + first == 0 { " > " } else { " | " };
            frame.render_widget(
                Line::from(vec![prompt.bold(), (*line).into()]),
                row(top + i),
            );
        }
        frame.set_cursor_position(((3 + x) as u16, (top + y - first) as u16));
        let keys = if self.session.state() != State::Idle {
            "Esc cancel   PgUp/PgDn scroll   /quit exit"
        } else if !wide {
            "F1 help   Ctrl+C quit"
        } else if !self.editor.text.is_empty() {
            "Enter submit   F2 newline   Esc clear   ←/→ move   F1 help"
        } else {
            "Enter submit   F1 help   PgUp/PgDn scroll   Ctrl+C quit"
        };
        frame.render_widget(keys.bold(), row(h - 1));
    }
}
