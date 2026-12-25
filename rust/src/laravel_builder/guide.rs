//! Model-free entry. Only the existing planner validates and emits bundles.
use super::*;
use std::io::{self, BufRead, IsTerminal};
use std::sync::atomic::{AtomicBool, Ordering};

fn ask(input: &mut impl BufRead, ui: &mut impl Write, label: &str) -> Result<String> {
    write!(ui, "{label} > ")?;
    ui.flush()?;
    read_answer(input)
}

fn read_answer(input: &mut impl BufRead) -> Result<String> {
    let mut bytes = Vec::new();
    input.take(131).read_until(b'\n', &mut bytes)?;
    ensure!(
        bytes.pop() == Some(b'\n'),
        "Cancelled or incomplete line (128 character limit)"
    );
    if bytes.last() == Some(&b'\r') {
        bytes.pop();
    }
    ensure!(
        bytes.len() <= 128 && bytes.iter().all(|b| (32..=126).contains(b)),
        "Use printable ASCII up to 128 characters"
    );
    let line = String::from_utf8(bytes)?;
    ensure!(line != ":cancel", "Cancelled");
    Ok(line)
}

/// Keep the local build's 64-byte cap and require a complete line, like the guide.
pub fn confirm_local_export(input: &mut impl BufRead, cancelled: &AtomicBool) -> Result<()> {
    ensure!(!cancelled.load(Ordering::SeqCst), "Export cancelled");
    let answer = read_answer(&mut input.take(64)).context("Export cancelled; no bundle written")?;
    ensure!(
        answer == "yes" && !cancelled.load(Ordering::SeqCst),
        "Export cancelled; no bundle written"
    );
    Ok(())
}

#[test]
fn local_export_requires_complete_exact_confirmation() {
    let cancelled = AtomicBool::new(false);
    let confirm = |line: &str| confirm_local_export(&mut line.as_bytes(), &cancelled);
    for line in ["yes\n", "yes\r\n"] {
        assert!(confirm(line).is_ok());
    }
    for line in [
        "",
        "yes",
        "yes\r",
        " yes\n",
        "yes \n",
        "yesNO\n",
        "no\n",
        ":cancel\n",
        &format!("yes{}cancel\n", " ".repeat(61)),
    ] {
        assert!(confirm(line).is_err());
    }
    cancelled.store(true, Ordering::SeqCst);
    assert!(confirm("yes\n").is_err());
}

fn check_field_name(name: &str) -> Result<()> {
    ensure!(
        !name.ends_with("_id") && !name.ends_with("_ids"),
        "Unsupported relationship-style field"
    );
    ensure!(
        field_ok(name),
        "Invalid or reserved field. Credentials are unsupported"
    );
    Ok(())
}

fn field(line: &str) -> Result<Field> {
    let parts: Vec<_> = line.split_ascii_whitespace().collect();
    let [name, kind, required, rest @ ..] = parts.as_slice() else {
        anyhow::bail!("Expected name type required|nullable [max]")
    };
    check_field_name(name)?;
    let kind = match *kind {
        "string" => Kind::String,
        "text" => Kind::Text,
        "integer" => Kind::Integer,
        "boolean" => Kind::Boolean,
        _ => anyhow::bail!("Unsupported type. Choose string, text, integer or boolean"),
    };
    let nullable = match *required {
        "required" => false,
        "nullable" => true,
        _ => anyhow::bail!("Choose required or nullable"),
    };
    let max_length = match rest {
        [] => None,
        [n] if n.bytes().all(|b| b.is_ascii_digit()) => {
            Some(n.parse().context("Invalid maximum length")?)
        }
        _ => anyhow::bail!("Expected one optional maximum length"),
    };
    Ok(Field {
        name: name.to_string(),
        kind,
        nullable,
        max_length,
    })
}

// A rejected field must not change the accepted specification.
fn field_step(spec: &mut Spec, line: &str) -> Result<bool> {
    match line {
        "undo" => {
            spec.fields.pop().context("No field to undo")?;
            Ok(false)
        }
        "done" => {
            ensure!(!spec.fields.is_empty(), "At least one field required");
            Ok(true)
        }
        _ => {
            ensure!(spec.fields.len() < MAX_FIELDS, "Too many fields");
            let next = field(line)?;
            ensure!(
                !spec.fields.iter().any(|f| f.name == next.name),
                "Duplicate field"
            );
            spec.fields.push(next);
            let validated = serde_json::to_vec(&spec)
                .map_err(anyhow::Error::from)
                .and_then(|raw| parse(&raw));
            if let Err(error) = validated {
                spec.fields.pop();
                return Err(error);
            }
            Ok(false)
        }
    }
}

fn read_fields(
    input: &mut impl BufRead,
    ui: &mut impl Write,
    spec: &mut Spec,
    interactive: bool,
) -> Result<()> {
    loop {
        let line = ask(input, ui, &format!("Fields entered: {}", spec.fields.len()))?;
        // Scope boundaries stay fatal even with interactive recovery. Never
        // quietly discard a relationship or credential request.
        if interactive && !matches!(line.as_str(), "done" | "undo") {
            if let Some(name) = line.split_ascii_whitespace().next() {
                check_field_name(name)?;
            }
        }
        match field_step(spec, &line) {
            Ok(true) => return Ok(()),
            Ok(false) => (),
            Err(error) if interactive => {
                writeln!(
                    ui,
                    "Input rejected: {error}. No changes. Correct it or type :cancel."
                )?;
            }
            Err(error) => return Err(error),
        }
    }
}

#[cfg(test)]
mod recovery_tests {
    use super::*;

    fn empty_spec() -> Spec {
        Spec {
            schema: 1,
            model: "Note".into(),
            table: "notes".into(),
            slug: "notes".into(),
            migration: "2026_12_24_120000".into(),
            fields: vec![],
            web_ui: true,
        }
    }

    #[test]
    fn interactive_corrections_match_clean_input_exactly() {
        let valid = "title string required 80\nmemo text nullable 200\ndone\n";
        let corrections = "done\nundo\ntitle string required 80\ntitle text required\n\
memo typo nullable\nmemo text unknown\nmemo text nullable 4097\n\
memo integer required 3\nmemo text nullable 200\ndone\n";
        let mut expected = empty_spec();
        let mut actual = empty_spec();
        read_fields(&mut valid.as_bytes(), &mut Vec::new(), &mut expected, false).unwrap();
        let mut ui = Vec::new();
        read_fields(&mut corrections.as_bytes(), &mut ui, &mut actual, true).unwrap();
        let got = plan(&serde_json::to_vec(&actual).unwrap()).unwrap();
        let expected = plan(&serde_json::to_vec(&expected).unwrap()).unwrap();
        assert_eq!(
            serde_json::to_vec_pretty(&got).unwrap(),
            serde_json::to_vec_pretty(&expected).unwrap()
        );
        let ui = String::from_utf8(ui).unwrap();
        assert_eq!(ui.matches("Input rejected:").count(), 7);
    }

    #[test]
    fn unsafe_input_and_cancellation_remain_fatal() {
        for tail in [
            "password string required\ndone\n",
            "customer_id integer required\ndone\n",
            "credential string required\ndone\n",
            ":cancel\ndone\n",
            "memo text nullable",
            "",
            "memo\u{001b} text nullable\ndone\n",
            &format!("{}\ndone\n", "x".repeat(130)),
        ] {
            let mut spec = empty_spec();
            let mut ui = Vec::new();
            let script = format!("title string required 80\n{tail}");
            assert!(read_fields(&mut script.as_bytes(), &mut ui, &mut spec, true).is_err());
            assert_eq!(spec.fields.len(), 1);
            assert_eq!(spec.fields[0].name, "title");
        }
    }

    #[test]
    fn redirected_input_still_fails_closed_without_mutating_valid_fields() {
        for bad in [
            "title text required",
            "memo typo nullable",
            "memo text nullable 4097",
            "memo integer required 3",
        ] {
            let mut spec = empty_spec();
            let script = format!("title string required 80\n{bad}\nmemo text nullable\ndone\n");
            let mut ui = Vec::new();
            assert!(read_fields(&mut script.as_bytes(), &mut ui, &mut spec, false).is_err());
            assert_eq!(spec.fields.len(), 1);
            assert_eq!(spec.fields[0].name, "title");
            assert!(!String::from_utf8(ui).unwrap().contains("Input rejected:"));
        }
    }
}

pub fn run(output: Option<&Path>, timestamp: Option<String>) -> Result<()> {
    let interactive = io::stdin().is_terminal() && io::stderr().is_terminal();
    let input = &mut io::stdin().lock();
    let ui = &mut io::stderr().lock();
    writeln!(
        ui,
        "Laravel 13 | one owner-scoped CRUD resource | JSON endpoints and optional Blade
Requires existing web authentication and bigint users. Owner and timestamps are automatic.
Unsupported: extra relationships, credentials, multiple resources or custom behavior.
Never enter secrets. Names cannot prove intent. Use :cancel at any prompt to stop."
    )?;
    match ask(
        input,
        ui,
        "Scope: crud / relationships / credentials / other",
    )?
    .as_str()
    {
        "crud" => (),
        "relationships" => anyhow::bail!("Unsupported: additional relationships"),
        "credentials" => anyhow::bail!("Unsupported: credentials"),
        _ => anyhow::bail!("Unsupported scope. Only one owner-scoped CRUD resource is available"),
    }
    let model = ask(input, ui, "Model (ProjectTask)")?;
    ensure!(model_ok(&model), "Invalid or reserved model name");
    let table = ask(input, ui, "Table (project_tasks, max 47 ASCII characters)")?;
    ensure!(
        table_ok(&table),
        "Invalid or reserved table name (max 47 ASCII characters)"
    );
    let slug = ask(input, ui, "Route slug (project-tasks)")?;
    ensure!(separated(&slug, b'-', 48), "Invalid route prefix");
    let hint = timestamp
        .as_ref()
        .map(|t| format!(" [Enter for {t} UTC]"))
        .unwrap_or_default();
    let mut migration = ask(input, ui, &format!("Migration YYYY_MM_DD_HHMMSS{hint}"))?;
    if migration.is_empty() {
        migration = timestamp.unwrap_or_default();
    }
    ensure!(timestamp_ok(&migration), "Invalid migration timestamp");
    let web_ui = match ask(input, ui, "Include Blade management screen? yes / no")?.as_str() {
        "yes" => true,
        "no" => false,
        _ => anyhow::bail!("Expected yes or no"),
    };
    let mut spec = Spec {
        schema: 1,
        model,
        table,
        slug,
        migration,
        web_ui,
        fields: vec![],
    };
    writeln!(
        ui,
        "Enter 1 to {MAX_FIELDS} fields: name type required|nullable [max]
Types: string (max 255), text (max 4096), integer, boolean. Omitted lengths use the maximum.
Example: title string required 80. Use undo to remove the last field or done to review."
    )?;
    loop {
        read_fields(input, ui, &mut spec, interactive)?;
        let bundle = plan(&serde_json::to_vec(&spec)?)?;
        writeln!(
            ui,
            "\nReview {} | table {} | /tinybuilder/{} | migration {} | Blade {}",
            spec.model,
            spec.table,
            spec.slug,
            spec.migration,
            if web_ui { "yes" } else { "no" }
        )?;
        if web_ui {
            writeln!(ui, "Blade management: /tinybuilder/{}/manage", spec.slug)?;
        }
        for f in &bundle.spec.fields {
            writeln!(
                ui,
                "  {} {} {}{}",
                f.name,
                serde_json::to_value(f.kind)?
                    .as_str()
                    .context("field type")?,
                if f.nullable { "nullable" } else { "required" },
                f.max_length
                    .map(|n| format!(" max {n}"))
                    .unwrap_or_default()
            )?;
        }
        for file in &bundle.files {
            writeln!(ui, "  {}", file.path)?;
        }
        let Some(path) = output else {
            writeln!(
                ui,
                "Preview only. No files written. Reusable UTF-8 specification follows on stdout."
            )?;
            writeln!(
                io::stdout().lock(),
                "{}",
                serde_json::to_string_pretty(&bundle.spec)?
            )?;
            return Ok(());
        };
        writeln!(ui,"Check every field against your request. Export only to a new directory outside your app: {}",crate::terminal(&path.display().to_string()))?;
        match ask(
            input,
            ui,
            "Type export to approve all fields, edit to return to fields, or :cancel",
        )?
        .as_str()
        {
            "edit" => continue,
            "export" => {
                emit(&bundle, path)?;
                writeln!(ui, "Bundle exported. No PHP or migrations executed.")?;
                return Ok(());
            }
            _ => anyhow::bail!("Export cancelled"),
        }
    }
}
