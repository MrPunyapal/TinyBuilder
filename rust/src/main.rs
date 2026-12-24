mod tui;
// Reuse the reviewed Windows process supervision and file/artifact checks.
// The historical examples and compile-pinned pilot remain unchanged.
#[cfg(windows)] #[allow(dead_code)] #[path="../examples/smoke/development.rs"] mod admission;
#[cfg(windows)] #[path="laravel_local_contract.rs"] mod contract;
#[cfg(windows)] #[allow(dead_code)] #[path="../examples/smoke/diagnostic.rs"] mod diagnostic;
#[cfg(windows)] #[allow(dead_code)] #[path="../examples/smoke/driver.rs"] mod driver;
#[cfg(windows)] #[allow(dead_code)] #[path="../examples/smoke/fixture.rs"] mod fixture;
#[cfg(windows)] #[allow(dead_code)] #[path="../examples/smoke/identity.rs"] mod identity;
#[cfg(windows)] mod laravel_local;
#[cfg(windows)] #[allow(dead_code)] #[path="../examples/smoke/policy.rs"] mod policy;
#[cfg(windows)] #[allow(dead_code)] #[path="../examples/smoke/contract.rs"] mod smoke;
#[cfg(windows)] #[allow(dead_code)] #[path="../examples/smoke/windows.rs"] mod windows;
#[cfg(windows)] #[path="laravel_local_wire.rs"] mod wire;
use anyhow::{ensure, Context, Result};
use clap::{Parser, Subcommand};
use std::{io::{self, Write}, path::PathBuf};
use tinybuilder::{agent::{self, Options, Protocol}, project::Project, runtime::{self, Runtime}, show, terminal};

fn product_version()->&'static str { include_str!("../PRODUCT_VERSION").trim() }

#[derive(Parser)]
#[command(name="tinybuilder", version=product_version(), about="Experimental local Laravel bundle planner and read-only codebase assistant")]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}
#[derive(Subcommand)]
enum Command {
    /// Enter and review one owner-scoped Laravel CRUD resource without JSON or a model.
    LaravelGuide {
        /// Offer export after review to a new directory with an existing parent.
        #[arg(long)] emit: Option<PathBuf>,
    },
    /// Inspect a trusted export and Laravel app. Exit 1 blocked, 3 manual review required.
    LaravelPreflight {
        #[arg(long)] bundle: PathBuf,
        #[arg(long)] project: PathBuf,
        /// Export a new review patch beside the sibling project and bundle. Never apply it.
        #[arg(long)] patch: Option<PathBuf>,
    },
    /// Preview a structured Laravel CRUD bundle; optional export to a new directory (no model).
    LaravelPlan {
        #[arg(long)] spec: PathBuf,
        #[arg(long)] emit: Option<PathBuf>,
    },
    /// Prepare a Laravel intent request or validate an imported response; no model is launched.
    LaravelIntent {
        #[arg(long)] prompt: String,
        #[arg(long)] migration: String,
        #[arg(long)] response: Option<PathBuf>,
    },
    /// Propose a Laravel CRUD spec with the verified existing local CPU profile (Windows).
    LaravelBuild {
        #[arg(long)] prompt: String,
        #[arg(long)] migration: Option<String>,
        #[arg(long)] runtime: Option<PathBuf>,
        #[arg(long)] model: Option<PathBuf>,
        #[arg(long)] confirm_local: bool,
        #[arg(long)] emit: Option<PathBuf>,
    },
    /// Open a read-only terminal session without a model.
    Tui {
        #[arg(long, default_value=".")] project: PathBuf,
    },
    App {
        #[arg(long)] project: Option<PathBuf>,
        #[arg(long)] runtime: Option<PathBuf>,
        #[arg(long)] model: Option<PathBuf>,
    },
    Chat {
        task: String,
        #[arg(long, default_value=".")] project: PathBuf,
        #[arg(long)] runtime: PathBuf,
        #[arg(long)] model: PathBuf,
        #[arg(long)] strict_json: bool,
        #[arg(long)] required_read: Option<String>,
    },
    /// Find relevant source without loading a model.
    Inspect {
        task: String,
        #[arg(long, default_value=".")] project: PathBuf,
    },
    /// Ask a read-only question using deterministic source selection.
    Grounded {
        task: String,
        #[arg(long, default_value=".")] project: PathBuf,
        #[arg(long)] runtime: PathBuf,
        #[arg(long)] model: PathBuf,
    },
    Read {
        path: String,
        #[arg(long, default_value=".")] project: PathBuf,
    },
    Search {
        query: String,
        #[arg(long, default_value=".")] project: PathBuf,
    },
    /// Check the project and the packaged runtime inventory without loading a model.
    Doctor {
        #[arg(long, default_value=".")] project: PathBuf,
        #[arg(long)] runtime: Option<PathBuf>,
    },
}
fn input(prompt: &str) -> Result<Option<String>> {
    print!("{prompt}");
    io::stdout().flush()?;
    let mut line = String::new();
    if io::stdin().read_line(&mut line)? == 0 { return Ok(None); }
    Ok(Some(line.trim().to_owned()))
}
fn yes(prompt: &str) -> bool {
    input(prompt).ok().flatten().is_some_and(|s| s == "yes")
}
fn entered_path(prompt: &str) -> Result<Option<PathBuf>> {
    Ok(input(prompt)?.and_then(|s| {
        let path = s.strip_prefix('"').and_then(|p| p.strip_suffix('"')).unwrap_or(&s);
        if path.is_empty() { None } else { Some(PathBuf::from(path)) }
    }))
}
fn choose(value: Option<PathBuf>, prompt: &str) -> Result<PathBuf> {
    match value {
        Some(p) => Ok(p),
        None => entered_path(prompt)?.context("No path selected"),
    }
}
fn installed_runtime() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    for candidate in [dir.join("runtime"), dir.parent()?.join("runtime")] {
        if candidate.join("runtime-manifest.json").is_file() { return Some(candidate); }
    }
    None
}
fn task(project: &Project, server: &Runtime, text: &str, protocol: Protocol, required: Option<String>) -> Result<()> {
    let complete = |request| server.complete(request);
    let activity = |event: &str| println!("{}", terminal(event));
    let result = match (protocol, required) {
        (Protocol::StrictJson, Some(path)) => tinybuilder::grounded::required_read(
            project, text, &path, tinybuilder::grounded::AnswerMode::Plain, complete, activity,
        )?,
        (protocol, required_read) => agent::run(
            project, text, Options { protocol, allow_write: false, required_read, max_rounds: 8 },
            complete, |_, _| false, activity,
        )?,
    };
    println!("Model response (verify factual claims):");
    show(&result.answer);
    println!("Evidence: {} file(s) read, {} searches, {} listings, {} approved edits.",
        result.reads.len(), result.searches, result.listings, result.edits);
    Ok(())
}
fn display_context(c:&tinybuilder::context::Context) {
    println!("Deterministic source selection:");
    for (f,(first,last)) in c.files.iter().zip(&c.ranges) {
        println!("Verified source: {} (lines {}–{}){}",terminal(&f.path),first,last,
            if f.truncated {" [excerpt only]"}else{""});
    }
    if c.incomplete {println!("Context incomplete; bounded scan and excerpt limits apply.");}
}
fn grounded(project:&Project,server:&Runtime,text:&str)->Result<()> {
    let c=tinybuilder::context::retrieve(project,text)?;
    display_context(&c);
    let req=tinybuilder::grounded::answer_request_with_ranges(text,&c.files,
        tinybuilder::grounded::AnswerMode::Plain,Some(&c.ranges))?;
    let answer=tinybuilder::grounded::decode_answer(&server.complete(req)?,tinybuilder::grounded::AnswerMode::Plain)?;
    println!("Model answer; verify factual claims:");
    show(&answer);
    Ok(())
}
// Normalize only Windows line endings in displayed source. Keep isolated
// control bytes escaped and leave model responses and source bytes untouched.
fn show_source(text: &str) {
    show(&text.replace("\r\n", "\n"));
}

fn inspect(project: &Project, question: &str) -> Result<()> {
    let c = tinybuilder::context::retrieve(project, question)?;
    display_context(&c);
    for f in c.files { println!("Source: {}", terminal(&f.path)); show_source(&f.text); }
    Ok(())
}
fn help() {
    println!("/cat PATH, /search TEXT, /inspect QUESTION (model-free)");
    println!("/model (load existing GGUF), /read PATH, /ask QUESTION, /strict, /help, /quit");
}
fn start_model(runtime_dir: &Option<PathBuf>, model: &PathBuf) -> Result<Runtime> {
    runtime::model_path(model).context("Select a readable compatible GGUF file")?;
    let root = choose(runtime_dir.clone().or_else(installed_runtime), "Absolute trusted runtime directory: ")?;
    println!("Starting CPU runtime; model compatibility and intelligence are not guaranteed.");
    Runtime::start(&root, model)
}
fn app(project: Option<PathBuf>, runtime_dir: Option<PathBuf>, model: Option<PathBuf>) -> Result<()> {
    println!("TinyBuilder 0.1 candidate — experimental, read-only. No automatic downloads.");
    let project = Project::new(&choose(project, "Project directory: ")?)?;
    let mut server = match model {
        Some(path) => Some(start_model(&runtime_dir, &path)?),
        None => {
            println!("Press Enter for model-free inspection. Use AI only with a separately qualified runtime and model.");
            match entered_path("Existing GGUF path (blank = model-free): ")? {
                Some(path) => match start_model(&runtime_dir, &path) {
                    Ok(runtime) => Some(runtime),
                    Err(err) => { eprintln!("Model startup failed: {}", terminal(&err.to_string())); None }
                },
                None => None,
            }
        }
    };
    if server.is_some() {
        println!("Ready. Ask a natural-language project question.");
    } else {
        println!("Model-free mode. Use /cat, /search or /inspect. Use /help for commands.");
    }
    help();
    let mut protocol = Protocol::Native;
    while let Some(line) = input("Task: ")? {
        if line.is_empty() { continue; }
        match line.as_str() {
            "/quit" => break,
            "/help" => help(),
            "/model" => {
                if server.is_some() {
                    println!("A model is already loaded. Restart TinyBuilder to select another.");
                } else if let Some(path) = entered_path("Existing GGUF path (blank = cancel): ")? {
                    match start_model(&runtime_dir, &path) {
                        Ok(runtime) => { server = Some(runtime); println!("Model ready."); }
                        Err(err) => eprintln!("Model startup failed: {}", terminal(&err.to_string())),
                    }
                }
            }
            "/strict" => {
                if protocol == Protocol::StrictJson {
                    protocol = Protocol::Native;
                    println!("Native tools selected.");
                } else if yes("Enable experimental strict JSON for this session? Type yes: ") {
                    protocol = Protocol::StrictJson;
                }
            }
            _ if line.starts_with("/read ") => {
                let Some(server) = server.as_ref() else {
                    println!("No model loaded; use /model or /cat.");
                    continue;
                };
                let path = line[6..].trim();
                if protocol != Protocol::StrictJson {
                    if !yes("Enable experimental strict JSON for verified reads this session? Type yes: ") {
                        println!("Read cancelled; no inference requested.");
                        continue;
                    }
                    protocol = Protocol::StrictJson;
                }
                let Some(question) = input("Question about this file (blank = summarize): ")? else { break; };
                let question = if question.is_empty() { "Summarize the file based on its actual contents.".to_owned() } else { question };
                if task(&project, server, &question, protocol, Some(path.to_owned())).is_err() {
                    println!("Read failed or required evidence missing; no final answer.");
                }
            }
            _ if line.starts_with("/ask ") => {
                if let Some(server) = server.as_ref() {
                    if grounded(&project,server,line[5..].trim()).is_err() {
                        println!("Context-first answer failed; specify a file or symbol.");
                    }
                } else { println!("No model loaded; use /model or /inspect."); }
            }
            _ if line.starts_with("/inspect ") => {
                if inspect(&project, line[9..].trim()).is_err() {
                    println!("Inspection failed; specify a file or symbol.");
                }
            }
            _ if line.starts_with("/cat ") => {
                match project.read(line[5..].trim()) {
                    Ok(read) => { println!("File read verified: {}", terminal(&read.path)); show_source(&read.text); if read.truncated { println!("[Truncated]"); } }
                    Err(_) => println!("Read rejected or unavailable."),
                }
            }
            _ if line.starts_with("/search ") => {
                match project.search(line[8..].trim()) {
                    Ok(rows) => show(&rows),
                    Err(_) => println!("Search rejected."),
                }
            }
            _ if line.starts_with('/') => help(),
            _ => {
                if let Some(server) = server.as_ref() {
                    if task(&project, server, &line, protocol, None).is_err() {
                        println!("Task failed or no verified final answer. No automatic retry.");
                    }
                } else {
                    println!("No model loaded; use /model or /inspect QUESTION.");
                }
            }
        }
    }
    Ok(())
}
fn run() -> Result<()> {
    let cli = Cli::try_parse().unwrap_or_else(|error| {
        // Keep Clap's normal help/version formatting. Its diagnostics can echo
        // arbitrary argv, including control characters before a session exists.
        let mut args = std::env::args_os();
        let program = args.next().unwrap_or_default();
        let name = program.to_string_lossy();
        if !error.use_stderr() && terminal(&name) == name {
            error.exit();
        }
        let rendered = error.to_string();
        // Preserve Clap's line breaks only when they cannot come from argv.
        let message = if std::iter::once(program).chain(args).any(|s| s.to_string_lossy().contains('\n')) {
            terminal(rendered.trim_end_matches('\n')) + "\n"
        } else {
            rendered.split('\n').map(terminal).collect::<Vec<_>>().join("\n")
        };
        if error.use_stderr() {
            let _ = io::stderr().write_all(message.as_bytes());
        } else {
            let _ = io::stdout().write_all(message.as_bytes());
        }
        std::process::exit(error.exit_code());
    });
    match cli.command.unwrap_or(Command::App { project:None,runtime:None,model:None }) {
        Command::LaravelGuide {emit} => {
            #[cfg(windows)]
            let timestamp = Some(laravel_local::utc_migration_timestamp());
            #[cfg(not(windows))]
            let timestamp = None;
            tinybuilder::laravel_builder::guide::run(emit.as_deref(),timestamp)
        },
        Command::LaravelPreflight {bundle,project,patch} => {
            tinybuilder::laravel_builder::preflight::inspect(&bundle, &project, patch.as_deref())?;
            // An inspection can never certify that an application is safe to modify.
            std::process::exit(3)
        },
        Command::LaravelPlan {spec,emit} => tinybuilder::laravel_builder::execute(&spec,emit.as_deref()),
        Command::LaravelIntent {prompt,migration,response} => tinybuilder::laravel_builder::execute_intent(&prompt,&migration,response.as_deref()),
        Command::LaravelBuild {prompt,migration,runtime,model,confirm_local,emit} => {
            #[cfg(windows)] {
                if let Some(path) = &emit {
                    ensure!(!path.try_exists()? && path.file_name().is_some(), "Output directory must not already exist");
                }
                ensure!(confirm_local,"Use --confirm-local to explicitly permit the pinned local CPU runtime. It is not an OS sandbox.");
                let home=std::env::current_exe()?.parent().context("Executable directory unavailable")?.to_owned();
                let runtime=runtime.unwrap_or_else(||home.join("runtime"));
                let model=model.unwrap_or_else(||home.join("models").join("1.5b.gguf"));
                let migration=migration.unwrap_or_else(laravel_local::utc_migration_timestamp);
                let spec=laravel_local::run(&prompt,&migration,&runtime,&model,confirm_local)?;
                let review=serde_json::to_string_pretty(&spec)?;
                if let Some(path) = emit {
                    // Review intent before exporting. No automatic application.
                    eprintln!("Review the model's proposed resource specification against your request:
{review}");
                    eprint!("Export bundle to the new directory? Type yes: ");
                    io::stderr().flush()?;
                    tinybuilder::laravel_builder::guide::confirm_local_export(
                        &mut io::stdin().lock(), &policy::CANCEL,
                    )?;
                    tinybuilder::laravel_builder::export_reviewed_spec(&spec,&path)?;
                    println!("Bundle exported to a new directory; PHP not started. Review files before integration.");
                } else {
                    println!("{review}");
                }
                Ok(())
            }
            #[cfg(not(windows))] {
                let _=(prompt,migration,runtime,model,confirm_local,emit);
                anyhow::bail!("This local model profile is Windows-only; use laravel-intent and laravel-plan for model-free review and export")
            }
        },
        Command::Tui {project} => tui::run(&project),
        Command::App {project,runtime,model} => app(project,runtime,model),
        Command::Chat {task:text,project,runtime,model,strict_json,required_read} => {
            let project = Project::new(&project)?;
            let server = Runtime::start(&runtime,&model)?;
            task(&project,&server,&text,if strict_json {Protocol::StrictJson} else {Protocol::Native},required_read)
        }
        Command::Inspect {task,project} => {
            inspect(&Project::new(&project)?, &task)
        }
        Command::Grounded {task,project,runtime,model} => {
            let project=Project::new(&project)?;
            let server=Runtime::start(&runtime,&model)?;
            grounded(&project,&server,&task)
        }
        Command::Read {path,project} => {
            let result = Project::new(&project)?.read(&path)?;
            println!("File read verified: {}", terminal(&result.path)); show_source(&result.text);
            if result.truncated { println!("[Truncated]"); }
            Ok(())
        }
        Command::Search {query,project} => {show(&Project::new(&project)?.search(&query)?); Ok(())}
        Command::Doctor {project,runtime} => {
            ensure!(Project::new(&project)?.root().is_dir(),"Project unavailable");
            println!("Project directory valid. Native Rust executable.");
            // Never scan adjacent directories from an unbound development build.
            let bundled = option_env!("TINYBUILDER_RUNTIME_MANIFEST_SHA256").is_some();
            let root = match runtime {
                Some(path) => Some(path),
                None if bundled => Some(std::env::current_exe()?.parent()
                    .context("Executable directory unavailable")?.join("runtime")),
                None => None,
            };
            if let Some(root) = root {
                ensure!(root.is_absolute(), "Use --runtime with an absolute trusted directory");
                let revision = runtime::verified_revision(&root)
                    .map_err(|err| anyhow::anyhow!("Runtime inventory check failed. Check the complete runtime directory. {err}"))?;
                println!("Runtime inventory verified for {}. This does not qualify inference or authenticate distribution.", terminal(&revision));
            } else {
                println!("Runtime not checked. Use --runtime with an absolute trusted directory.");
            }
            println!("Model-free checks only. No model or server started.");
            println!("For interactive inspection, run tinybuilder tui --project PATH.");
            Ok(())
        }
    }
}
fn main() {
    if let Err(err) = run() {
        eprintln!("TinyBuilder operation failed: {}", terminal(&err.to_string()));
        std::process::exit(1);
    }
}
