//! One transient, read-only session. Only the engine constructs completions.
use crate::{context, project::Project, terminal};
use std::{
    collections::VecDeque,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
};

pub const INPUT_BYTES: usize = 8192;
const EVENTS: usize = 80;
const HISTORY_BYTES: usize = 128 * 1024;
const EVENT_BYTES: usize = 64 * 1024;
const EVENT_LINES: usize = 512;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    User,
    Info,
    Tool,
    Evidence,
    Success,
    Error,
    Cancelled,
    Unavailable,
}

pub struct Activity {
    pub kind: Kind,
    /// LF separates display lines. All other controls are escaped.
    pub text: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Idle,
    Running,
    Cancelling,
    Closed,
}

#[derive(Clone, Copy)]
enum Command {
    Help,
    Status,
    Project,
    Clear,
    Quit,
    Inspect(Inspection),
    Unavailable,
}

const COMMANDS: &[(&str, &str, Command)] = &[
    ("/cat", "PATH", Command::Inspect(Inspection::Read)),
    ("/search", "TEXT", Command::Inspect(Inspection::Search)),
    ("/inspect", "QUESTION", Command::Inspect(Inspection::Select)),
    ("/project", "", Command::Project),
    ("/status", "", Command::Status),
    ("/clear", "", Command::Clear),
    ("/help", "", Command::Help),
    ("/quit", "", Command::Quit),
    ("/model", "", Command::Unavailable),
    ("/agents", "", Command::Unavailable),
    ("/context", "", Command::Unavailable),
    ("/diff", "", Command::Unavailable),
    ("/approve", "", Command::Unavailable),
    ("/stats", "", Command::Unavailable),
    ("/history", "", Command::Unavailable),
    ("/mcp", "", Command::Unavailable),
    ("/settings", "", Command::Unavailable),
];

fn help() -> String {
    let mut active = Vec::new();
    let mut reserved = Vec::new();
    for &(name, arg, command) in COMMANDS {
        match command {
            Command::Unavailable => reserved.push(name),
            _ if arg.is_empty() => active.push(name.to_owned()),
            _ => active.push(format!("{name} {arg}")),
        }
    }
    format!(
        "{}\nUnavailable here: {}",
        active.join("  "),
        reserved.join(" ")
    )
}

#[derive(Clone, Copy)]
enum Inspection {
    Read,
    Search,
    Select,
}

pub struct Job {
    project: Arc<Project>,
    cancel: Arc<AtomicBool>,
    request: Inspection,
    arg: String,
}

pub struct Completion {
    cancel: Arc<AtomicBool>,
    result: Result<Vec<Activity>, &'static str>,
}

impl Job {
    /// The only dispatch surface. No runtime, callbacks or arbitrary tool names.
    pub fn run(self) -> Completion {
        let result = if self.cancel.load(Ordering::Relaxed) {
            Err("Cancelled")
        } else {
            self.inspect()
        };
        Completion {
            cancel: self.cancel,
            result,
        }
    }

    fn inspect(&self) -> Result<Vec<Activity>, &'static str> {
        let mut events = vec![];
        match self.request {
            Inspection::Read => {
                let file = self
                    .project
                    .read(&self.arg)
                    .map_err(|_| "Read rejected or unavailable.")?;
                let suffix = if file.truncated { " [truncated]" } else { "" };
                events.push(Activity::new(
                    Kind::Evidence,
                    &format!("{}{suffix}\n{}", file.path, file.text),
                ));
            }
            Inspection::Search => {
                let rows = self
                    .project
                    .search(&self.arg)
                    .map_err(|_| "Search rejected. Use 1–200 bytes.")?;
                events.push(Activity::new(
                    Kind::Evidence,
                    if rows.is_empty() {
                        "No matches."
                    } else {
                        &rows
                    },
                ));
            }
            Inspection::Select => {
                let found = context::retrieve(&self.project, &self.arg)
                    .map_err(|_| "Inspection failed. Specify a readable file or symbol.")?;
                for (file, (first, last)) in found.files.iter().zip(found.ranges) {
                    let suffix = if file.truncated { " [excerpt]" } else { "" };
                    events.push(Activity::new(
                        Kind::Evidence,
                        &format!(
                            "{} • lines {first}–{last}{suffix}\n{}",
                            file.path, file.text
                        ),
                    ));
                }
                if found.incomplete {
                    events.push(Activity::new(
                        Kind::Info,
                        "Incomplete context. Scan or excerpt limits apply.",
                    ));
                }
            }
        }
        Ok(events)
    }
}

impl Activity {
    fn new(kind: Kind, raw: &str) -> Self {
        let mut text = String::new();
        for (i, line) in raw.lines().enumerate() {
            if i == EVENT_LINES {
                text.push_str("\n[display truncated]");
                break;
            }
            if i > 0 {
                text.push('\n');
            }
            let escaped = terminal(line);
            if text.len() + escaped.len() > EVENT_BYTES {
                let mut end = EVENT_BYTES.saturating_sub(text.len());
                while !escaped.is_char_boundary(end) {
                    end -= 1;
                }
                text.push_str(&escaped[..end]);
                text.push_str("\n[display truncated]");
                break;
            }
            text.push_str(&escaped);
        }
        Self { kind, text }
    }
}

pub struct Session {
    project: Arc<Project>,
    name: String,
    history: VecDeque<Activity>,
    bytes: usize,
    active: Option<Arc<AtomicBool>>,
    closed: bool,
}

impl Session {
    pub fn open(path: &std::path::Path) -> anyhow::Result<Self> {
        let project = Project::new(path)?;
        let name = terminal(&project.root().to_string_lossy());
        let mut session = Self {
            project: Arc::new(project),
            name,
            history: VecDeque::new(),
            bytes: 0,
            active: None,
            closed: false,
        };
        session.push(
            Kind::Info,
            "Inspect local files with /inspect QUESTION, /cat PATH or /search TEXT.",
        );
        Ok(session)
    }

    pub fn project(&self) -> &str {
        &self.name
    }
    pub fn history(&self) -> &VecDeque<Activity> {
        &self.history
    }
    pub fn state(&self) -> State {
        match &self.active {
            _ if self.closed => State::Closed,
            Some(flag) if flag.load(Ordering::Relaxed) => State::Cancelling,
            Some(_) => State::Running,
            None => State::Idle,
        }
    }

    fn record(&mut self, event: Activity) {
        self.bytes += event.text.len();
        self.history.push_back(event);
        while self.history.len() > EVENTS || self.bytes > HISTORY_BYTES {
            self.bytes -= self.history.pop_front().unwrap().text.len();
        }
    }

    fn push(&mut self, kind: Kind, text: &str) {
        self.record(Activity::new(kind, text));
    }

    /// Only explicit slash commands can request inspection. A submission is one
    /// command, even when pasted text or an inspection question spans lines.
    pub fn submit(&mut self, input: &str) -> Option<Job> {
        if self.closed {
            return None;
        }
        if input.len() > INPUT_BYTES || input.chars().any(|c| c.is_control() && c != '\n') {
            self.push(
                Kind::Error,
                "Input too long or contains control characters.",
            );
            return None;
        }
        let input = input.trim();
        if input.is_empty() {
            return None;
        }
        if self.active.is_some() && input != "/quit" {
            self.push(Kind::Error, "Inspection busy. Wait or cancel first.");
            return None;
        }
        self.push(Kind::User, input);
        let (name, arg) = input
            .split_once(' ')
            .map_or((input, ""), |(n, a)| (n, a.trim()));
        let Some(&(_, usage, command)) = COMMANDS.iter().find(|(n, _, _)| *n == name) else {
            if input.starts_with('/') {
                self.push(Kind::Error, "Unknown command. Use /help.");
            } else {
                self.push(
                    Kind::Unavailable,
                    "No model connected. Try /inspect QUESTION.",
                );
            }
            return None;
        };
        if usage.is_empty() != arg.is_empty()
            || (input.contains('\n') && !matches!(command, Command::Inspect(Inspection::Select)))
        {
            self.push(Kind::Error, &format!("Usage: {name} {usage}"));
            return None;
        }
        match command {
            Command::Help => self.push(Kind::Info, &help()),
            Command::Status => self.push(
                Kind::Info,
                "Read-only • runtime off • no model\nAvailable: read, search and inspect\nUnavailable: writes, execution and MCP",
            ),
            Command::Project => self.record(Activity::new(Kind::Info, &self.name)),
            Command::Clear => { self.history.clear(); self.bytes = 0; }
            Command::Quit => { self.cancel(); self.closed = true; }
            Command::Unavailable => self.push(Kind::Unavailable, "Unavailable in this read-only session."),
            Command::Inspect(request) => {
                let cancel = Arc::new(AtomicBool::new(false));
                self.active = Some(cancel.clone());
                self.push(Kind::Tool, &format!("Running {name}"));
                return Some(Job { project: self.project.clone(), cancel, request, arg:arg.into() });
            }
        };

        None
    }

    pub fn cancel(&mut self) {
        if let Some(flag) = &self.active {
            flag.store(true, Ordering::Relaxed);
        }
    }

    pub fn finish(&mut self, completion: Completion) {
        if self.closed
            || !self
                .active
                .as_ref()
                .is_some_and(|id| Arc::ptr_eq(id, &completion.cancel))
        {
            return;
        }
        if self.state() == State::Cancelling {
            self.push(Kind::Cancelled, "Inspection cancelled. Results discarded.");
        } else {
            match completion.result {
                Ok(events) => {
                    for event in events {
                        self.record(event);
                    }
                    self.push(Kind::Success, "Inspection complete.");
                }
                Err(message) => self.push(Kind::Error, message),
            }
        }
        self.active = None;
    }

    pub fn worker_failed(&mut self) {
        if self.active.take().is_some() && !self.closed {
            self.push(
                Kind::Error,
                "Inspection worker failed. No result available.",
            );
        }
    }
}
