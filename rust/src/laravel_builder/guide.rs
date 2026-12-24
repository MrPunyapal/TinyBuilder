//! Model-free entry. Only the existing planner validates and emits bundles.
use super::*;
use std::io::{self, BufRead};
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

fn field(line: &str) -> Result<Field> {
    let parts: Vec<_> = line.split_ascii_whitespace().collect();
    let [name, kind, required, rest @ ..] = parts.as_slice() else {
        anyhow::bail!("Expected name type required|nullable [max]")
    };
    ensure!(
        !name.ends_with("_id") && !name.ends_with("_ids"),
        "Unsupported relationship-style field"
    );
    ensure!(
        field_ok(name),
        "Invalid or reserved field. Credentials are unsupported"
    );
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

pub fn run(output: Option<&Path>, timestamp: Option<String>) -> Result<()> {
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
    let table = ask(input, ui, "Table (project_tasks)")?;
    ensure!(table_ok(&table), "Invalid or reserved table name");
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
        let line = ask(input, ui, &format!("Fields entered: {}", spec.fields.len()))?;
        match line.as_str() {
            "undo" => {
                spec.fields.pop().context("No field to undo")?;
                continue;
            }
            "done" => ensure!(!spec.fields.is_empty(), "At least one field required"),
            _ => {
                ensure!(spec.fields.len() < MAX_FIELDS, "Too many fields");
                let next = field(&line)?;
                ensure!(
                    !spec.fields.iter().any(|f| f.name == next.name),
                    "Duplicate field"
                );
                spec.fields.push(next);
                parse(&serde_json::to_vec(&spec)?)?;
                continue;
            }
        }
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
