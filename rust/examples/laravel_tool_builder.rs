//! Experimental tool-first Laravel resource planner. No model calls, app mutation,
//! package installation, or execution of emitted PHP. Templates are authored Rust constants.
use anyhow::{bail, ensure, Context, Result};
use serde::{
    de::{value::MapAccessDeserializer, MapAccess, Visitor},
    Deserialize, Deserializer, Serialize,
};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    fmt,
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::Path,
};

const MAX_SPEC: usize = 8192;
const MAX_FIELDS: usize = 16;
const MAX_BUNDLE: usize = 65536;

struct Object<T>(T);
impl<'de, T: Deserialize<'de>> Deserialize<'de> for Object<T> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        struct ReadObject<T>(std::marker::PhantomData<T>);
        impl<'de, T: Deserialize<'de>> Visitor<'de> for ReadObject<T> {
            type Value = Object<T>;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("JSON object")
            }
            fn visit_map<A: MapAccess<'de>>(
                self,
                map: A,
            ) -> std::result::Result<Self::Value, A::Error> {
                T::deserialize(MapAccessDeserializer::new(map)).map(Object)
            }
        }
        d.deserialize_map(ReadObject(std::marker::PhantomData))
    }
}
#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum Kind {
    String,
    Text,
    Integer,
    Boolean,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawField {
    name: String,
    kind: Kind,
    nullable: bool,
    max_length: Option<u16>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawSpec {
    schema: u8,
    model: String,
    table: String,
    slug: String,
    migration: String,
    fields: Vec<Object<RawField>>,
}
#[derive(Serialize)]
struct Field {
    name: String,
    kind: Kind,
    nullable: bool,
    max_length: Option<u16>,
}
#[derive(Serialize)]
struct Spec {
    schema: u8,
    model: String,
    table: String,
    slug: String,
    migration: String,
    fields: Vec<Field>,
}
#[derive(Serialize)]
struct Artifact {
    path: String,
    bytes: usize,
    sha256: String,
    content: String,
}
#[derive(Serialize)]
struct Bundle {
    schema: u8,
    kind: &'static str,
    framework: &'static str,
    spec: Spec,
    registration: String,
    preconditions: Vec<&'static str>,
    test_plan: Vec<&'static str>,
    files: Vec<Artifact>,
}

fn sha(s: &str) -> String {
    format!("{:x}", Sha256::digest(s.as_bytes()))
}
fn device(s: &str) -> bool {
    let s = s.to_ascii_lowercase();
    matches!(s.as_str(), "con" | "prn" | "aux" | "nul")
        || ((s.starts_with("com") || s.starts_with("lpt"))
            && s.len() == 4
            && s.as_bytes()[3].is_ascii_digit())
}
fn model_ok(s: &str) -> bool {
    let lower = s.to_ascii_lowercase();
    // PHP reserved words and imported class names. Deliberately conservative.
    const RESERVED: &[&str] = &[
        "abstract",
        "and",
        "array",
        "as",
        "break",
        "callable",
        "case",
        "catch",
        "class",
        "clone",
        "const",
        "continue",
        "declare",
        "default",
        "die",
        "do",
        "echo",
        "else",
        "elseif",
        "empty",
        "enddeclare",
        "endfor",
        "endforeach",
        "endif",
        "endswitch",
        "endwhile",
        "enum",
        "eval",
        "exit",
        "extends",
        "false",
        "final",
        "finally",
        "fn",
        "for",
        "foreach",
        "function",
        "global",
        "goto",
        "if",
        "implements",
        "include",
        "include_once",
        "instanceof",
        "insteadof",
        "int",
        "interface",
        "isset",
        "list",
        "match",
        "mixed",
        "namespace",
        "new",
        "never",
        "null",
        "object",
        "or",
        "parent",
        "print",
        "private",
        "protected",
        "public",
        "readonly",
        "require",
        "require_once",
        "resource",
        "return",
        "self",
        "static",
        "string",
        "switch",
        "throw",
        "trait",
        "true",
        "try",
        "unset",
        "use",
        "var",
        "void",
        "while",
        "xor",
        "yield",
        "yield_from",
        "bool",
        "float",
        "iterable",
        "numeric",
        "model",
        "controller",
        "request",
        "response",
        "jsonresponse",
        "migration",
        "schema",
        "blueprint",
        "route",
        "builder",
        "user",
    ];
    (1..=48).contains(&s.len())
        && s.as_bytes()[0].is_ascii_uppercase()
        && s.bytes().all(|b| b.is_ascii_alphanumeric())
        && !RESERVED.contains(&lower.as_str())
        && !device(s)
}
fn separated(s: &str, sep: u8, max: usize) -> bool {
    (1..=max).contains(&s.len())
        && s.as_bytes()[0].is_ascii_lowercase()
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == sep)
        && s.as_bytes().split(|b| *b == sep).all(|p| !p.is_empty())
        && !device(s)
}
fn table_ok(s: &str) -> bool {
    const RESERVED: &[&str] = &[
        "users",
        "password_reset_tokens",
        "sessions",
        "jobs",
        "job_batches",
        "failed_jobs",
        "cache",
        "cache_locks",
        "migrations",
        "personal_access_tokens",
    ];
    separated(s, b'_', 48) && !RESERVED.contains(&s)
}
fn field_ok(s: &str) -> bool {
    const RESERVED: &[&str] = &[
        "id",
        "user_id",
        "null",
        "true",
        "false",
        "owner_id",
        "created_at",
        "updated_at",
        "deleted_at",
        "password",
        "password_hash",
        "remember_token",
        "email_verified_at",
        "token",
        "secret",
        "api_key",
        "access_token",
        "refresh_token",
        "attributes",
        "relations",
        "exists",
        "was_recently_created",
        "incrementing",
        "timestamps",
        "casts",
        "fillable",
        "guarded",
        "hidden",
        "visible",
        "appends",
        "connection",
        "table",
        "primary_key",
        "key_type",
        "date_format",
        "per_page",
        "touches",
    ];
    // Reject obvious credentials rather than silently generating plaintext storage.
    separated(s, b'_', 40)
        && !RESERVED.contains(&s)
        && !s
            .split('_')
            .any(|x| matches!(x, "password" | "secret" | "token" | "credential"))
}
fn timestamp_ok(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() != 17
        || b[4] != b'_'
        || b[7] != b'_'
        || b[10] != b'_'
        || b.iter()
            .enumerate()
            .any(|(i, v)| !matches!(i, 4 | 7 | 10) && !v.is_ascii_digit())
    {
        return false;
    }
    let nums = |a: usize, z: usize| s[a..z].parse::<u32>().unwrap_or(0);
    let (y, m, d, h, min, sec) = (
        nums(0, 4),
        nums(5, 7),
        nums(8, 10),
        nums(11, 13),
        nums(13, 15),
        nums(15, 17),
    );
    let month_days = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) => 29,
        2 => 28,
        _ => 0,
    };
    (2000..=9999).contains(&y) && d >= 1 && d <= month_days && h < 24 && min < 60 && sec < 60
}
fn parse(raw: &[u8]) -> Result<Spec> {
    ensure!(!raw.is_empty() && raw.len() <= MAX_SPEC, "spec size");
    let Object(s): Object<RawSpec> =
        serde_json::from_slice(raw).map_err(|_| anyhow::anyhow!("invalid structured spec"))?;
    ensure!(
        s.schema == 1
            && model_ok(&s.model)
            && table_ok(&s.table)
            && separated(&s.slug, b'-', 48)
            && timestamp_ok(&s.migration),
        "invalid resource identity"
    );
    ensure!((1..=MAX_FIELDS).contains(&s.fields.len()), "field count");
    let mut seen = BTreeSet::new();
    let mut fields = Vec::new();
    for Object(f) in s.fields {
        ensure!(
            field_ok(&f.name) && seen.insert(f.name.clone()),
            "unsafe or duplicate field"
        );
        let max = match f.kind {
            Kind::String => {
                let n = f.max_length.unwrap_or(255);
                ensure!((1..=255).contains(&n), "string length");
                Some(n)
            }
            Kind::Text => {
                let n = f.max_length.unwrap_or(4096);
                ensure!((1..=4096).contains(&n), "text length");
                Some(n)
            }
            Kind::Integer | Kind::Boolean => {
                ensure!(f.max_length.is_none(), "length for non-string");
                None
            }
        };
        fields.push(Field {
            name: f.name,
            kind: f.kind,
            nullable: f.nullable,
            max_length: max,
        });
    }
    Ok(Spec {
        schema: 1,
        model: s.model,
        table: s.table,
        slug: s.slug,
        migration: s.migration,
        fields,
    })
}
const MODEL: &str = r#"<?php

declare(strict_types=1);

namespace App\Models\TinyBuilder;

use Illuminate\Database\Eloquent\Model;

final class {{MODEL}} extends Model
{
    protected $table = '{{TABLE}}';

    protected $fillable = [
{{FILLABLE}}
    ];

    protected $hidden = ['user_id'];

    protected $casts = [
{{CASTS}}
    ];
}
"#;
const MIGRATION: &str = r#"<?php

declare(strict_types=1);

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('{{TABLE}}', function (Blueprint $table): void {
            $table->id();
            $table->foreignId('user_id')->constrained('users')->restrictOnDelete();
{{COLUMNS}}
            $table->timestamps();
            $table->index(['user_id', 'id']);
        });
    }

    public function down(): void
    {
        Schema::dropIfExists('{{TABLE}}');
    }
};
"#;
const CONTROLLER: &str = r#"<?php

declare(strict_types=1);

namespace App\Http\Controllers\TinyBuilder;

use App\Models\TinyBuilder\{{MODEL}};
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;
use Illuminate\Http\Response;

final class {{MODEL}}Controller
{
    public function index(Request $request): JsonResponse
    {
        return response()->json({{MODEL}}::query()
            ->where('user_id', $this->owner($request))
            ->orderBy('id')
            ->paginate(20));
    }

    public function store(Request $request): JsonResponse
    {
        $owner = $this->owner($request);
        $validated = $request->validate([
{{CREATE_RULES}}
        ]);

        $item = new {{MODEL}}($validated);
        $item->user_id = $owner;
        $item->save();

        return response()->json($item->refresh(), 201);
    }

    public function show(Request $request, string $id): JsonResponse
    {
        return response()->json($this->owned($request, $id));
    }

    public function update(Request $request, string $id): JsonResponse
    {
        $item = $this->owned($request, $id);
        $validated = $request->validate([
{{UPDATE_RULES}}
        ]);

        $item->fill($validated);
        $item->save();

        return response()->json($item->refresh());
    }

    public function destroy(Request $request, string $id): Response
    {
        $this->owned($request, $id)->delete();

        return response()->noContent();
    }

    private function owner(Request $request): int|string
    {
        $user = $request->user();
        abort_if($user === null, 401);

        return $user->getAuthIdentifier();
    }

    private function owned(Request $request, string $id): {{MODEL}}
    {
        return {{MODEL}}::query()
            ->where('user_id', $this->owner($request))
            ->whereKey($id)
            ->firstOrFail();
    }
}
"#;
const ROUTES: &str = r#"<?php

declare(strict_types=1);

use App\Http\Controllers\TinyBuilder\{{MODEL}}Controller;
use Illuminate\Support\Facades\Route;

Route::middleware('auth:web')->prefix('tinybuilder/{{SLUG}}')->group(function (): void {
    Route::get('/', [{{MODEL}}Controller::class, 'index']);
    Route::post('/', [{{MODEL}}Controller::class, 'store']);
    Route::get('/{id}', [{{MODEL}}Controller::class, 'show'])->whereNumber('id');
    Route::patch('/{id}', [{{MODEL}}Controller::class, 'update'])->whereNumber('id');
    Route::delete('/{id}', [{{MODEL}}Controller::class, 'destroy'])->whereNumber('id');
});
"#;
fn line_rules(f: &Field, update: bool) -> String {
    let mut rules = vec!["'bail'".to_string()];
    if update {
        rules.push("'sometimes'".into());
    }
    rules.push(
        if f.nullable {
            "'nullable'"
        } else {
            "'required'"
        }
        .into(),
    );
    match f.kind {
        Kind::String | Kind::Text => {
            rules.push("'string'".into());
            rules.push(format!("'max:{}'", f.max_length.unwrap()));
        }
        Kind::Integer => {
            rules.push("'integer'".into());
            rules.push("'between:-2147483648,2147483647'".into());
        }
        Kind::Boolean => rules.push("'boolean'".into()),
    }
    format!("            '{}' => [{}],", f.name, rules.join(", "))
}
fn artifact(path: String, content: String) -> Artifact {
    Artifact {
        path,
        bytes: content.len(),
        sha256: sha(&content),
        content,
    }
}
fn plan(raw: &[u8]) -> Result<Bundle> {
    let spec = parse(raw)?;
    let fill = spec
        .fields
        .iter()
        .map(|f| format!("        '{}',", f.name))
        .collect::<Vec<_>>()
        .join("\n");
    let casts = spec
        .fields
        .iter()
        .map(|f| {
            let k = match f.kind {
                Kind::String | Kind::Text => "string",
                Kind::Integer => "integer",
                Kind::Boolean => "boolean",
            };
            format!("        '{}' => '{}',", f.name, k)
        })
        .collect::<Vec<_>>()
        .join("\n");
    let columns = spec
        .fields
        .iter()
        .map(|f| {
            let expr = match f.kind {
                Kind::String => format!("string('{}', {})", f.name, f.max_length.unwrap()),
                Kind::Text => format!("text('{}')", f.name),
                Kind::Integer => format!("integer('{}')", f.name),
                Kind::Boolean => format!("boolean('{}')", f.name),
            };
            format!(
                "            $table->{expr}{};",
                if f.nullable { "->nullable()" } else { "" }
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let create = spec
        .fields
        .iter()
        .map(|f| line_rules(f, false))
        .collect::<Vec<_>>()
        .join("\n");
    let update = spec
        .fields
        .iter()
        .map(|f| line_rules(f, true))
        .collect::<Vec<_>>()
        .join("\n");
    let files = vec![
        artifact(
            format!("app/Models/TinyBuilder/{}.php", spec.model),
            MODEL
                .replace("{{MODEL}}", &spec.model)
                .replace("{{TABLE}}", &spec.table)
                .replace("{{FILLABLE}}", &fill)
                .replace("{{CASTS}}", &casts),
        ),
        artifact(
            format!(
                "app/Http/Controllers/TinyBuilder/{}Controller.php",
                spec.model
            ),
            CONTROLLER
                .replace("{{MODEL}}", &spec.model)
                .replace("{{CREATE_RULES}}", &create)
                .replace("{{UPDATE_RULES}}", &update),
        ),
        artifact(
            format!(
                "database/migrations/{}_create_{}_table.php",
                spec.migration, spec.table
            ),
            MIGRATION
                .replace("{{TABLE}}", &spec.table)
                .replace("{{COLUMNS}}", &columns),
        ),
        artifact(
            format!("routes/tinybuilder/{}.php", spec.slug),
            ROUTES
                .replace("{{MODEL}}", &spec.model)
                .replace("{{SLUG}}", &spec.slug),
        ),
    ];
    let total = files.iter().map(|f| f.bytes).sum::<usize>();
    ensure!(
        total <= MAX_BUNDLE && files.iter().all(|f| !f.content.contains("{{")),
        "bundle limit or unresolved template"
    );
    let registration = format!("require __DIR__.'/tinybuilder/{}.php';", spec.slug);
    Ok(Bundle{schema:1,kind:"laravel_crud_plan",framework:"Laravel 13, standard bigint users primary key, existing web authentication and CSRF",
        spec,registration,
        preconditions:vec!["Review the bundle before copying any file. No existing app is modified by this tool.","Verify target class, table, migration filename, route fragment and URL prefix are unused.","Existing users table must use the standard Laravel bigint primary key and web guard.","Copy only into the intended Laravel application and append the registration snippet once to routes/web.php; retain normal web middleware and CSRF.","Review migration before running it. User deletion is restricted while owned resources exist. No frontend is generated."],
        test_plan:vec!["Anonymous JSON requests are unauthorized on all endpoints.","Owner can create, read, paginate, partially update and delete.","Validate required fields, lengths, integer range and boolean type.","Nullable optional fields may be omitted or explicitly set null; PATCH does not reset omitted fields.","Ignore forged owner and extra fields; never expose another user's resources.","Verify missing/nonnumeric IDs, database effects and restrictive foreign key; review migration rollback."],
        files})
}
fn read_spec(path: &Path) -> Result<Vec<u8>> {
    let file = File::open(path).context("open spec")?;
    ensure!(file.metadata()?.is_file(), "regular spec required");
    let mut raw = Vec::new();
    file.take((MAX_SPEC + 1) as u64).read_to_end(&mut raw)?;
    ensure!(raw.len() <= MAX_SPEC, "spec size");
    Ok(raw)
}
fn create_file(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut f = OpenOptions::new().write(true).create_new(true).open(path)?;
    f.write_all(bytes)?;
    f.sync_all()?;
    Ok(())
}
fn emit(bundle: &Bundle, root: &Path) -> Result<()> {
    // Exclusive new output directory. No existing path is overwritten or patched.
    // Not a sandbox against a concurrent hostile filesystem writer.
    ensure!(root.file_name().is_some(), "new directory required");
    fs::create_dir(root).context("output must be a new directory with an existing parent")?;
    for f in &bundle.files {
        let dest = root.join(&f.path);
        fs::create_dir_all(dest.parent().context("file parent")?)?;
        create_file(&dest, f.content.as_bytes())?;
    }
    create_file(
        &root.join("tinybuilder-plan.json"),
        serde_json::to_string_pretty(bundle)?.as_bytes(),
    )?;
    Ok(())
}
fn main() -> Result<()> {
    let args = std::env::args_os().skip(1).collect::<Vec<_>>();
    if args.is_empty() || args[0] == "--help" {
        println!("Experimental Laravel tool builder\nUsage: laravel_tool_builder --spec FILE [--emit NEW_DIRECTORY]\nDefault: print deterministic plan. Emit never modifies an existing directory or executes PHP.");
        return Ok(());
    }
    if !matches!(args.len(), 2 | 4)
        || args[0] != "--spec"
        || (args.len() == 4 && args[2] != "--emit")
    {
        bail!("invalid arguments; use --help")
    }
    let bundle = plan(&read_spec(Path::new(&args[1]))?)?;
    if args.len() == 4 {
        emit(&bundle, Path::new(&args[3]))?;
        println!(
            "Emitted {} files plus review plan into a new directory; PHP not executed.",
            bundle.files.len()
        );
    } else {
        println!("{}", serde_json::to_string_pretty(&bundle)?);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};
    fn spec() -> Value {
        json!({"schema":1,"model":"LabNote","table":"lab_notes","slug":"lab-notes","migration":"2026_12_23_000001","fields":[{"name":"title","kind":"string","nullable":false,"max_length":40},{"name":"memo","kind":"text","nullable":true},{"name":"rank","kind":"integer","nullable":false},{"name":"active","kind":"boolean","nullable":false}]})
    }
    fn go(v: &Value) -> Result<Bundle> {
        plan(v.to_string().as_bytes())
    }
    #[test]
    fn reusable_plan_is_deterministic_and_complete() {
        let b = go(&spec()).unwrap();
        let b2 = go(&spec()).unwrap();
        assert_eq!(
            serde_json::to_string(&b).unwrap(),
            serde_json::to_string(&b2).unwrap()
        );
        assert_eq!(b.files.len(), 4);
        assert!(b.files.iter().all(|f| f.bytes == f.content.len()
            && f.sha256 == sha(&f.content)
            && !f.content.contains("{{")));
        assert_eq!(
            b.registration,
            "require __DIR__.'/tinybuilder/lab-notes.php';"
        );
        let m = &b.files[2].content;
        assert!(m.contains("foreignId('user_id')->constrained('users')->restrictOnDelete()"));
        assert!(m.contains("string('title', 40)"));
        assert!(m.contains("text('memo')->nullable()"));
        assert!(m.contains("integer('rank')"));
        assert!(m.contains("boolean('active')"));
        assert!(m.contains("Schema::dropIfExists('lab_notes')"));
    }
    #[test]
    fn ownership_and_validation_are_explicit() {
        let b = go(&spec()).unwrap();
        let m = &b.files[0].content;
        let c = &b.files[1].content;
        let r = &b.files[3].content;
        assert!(!m
            .split("$fillable")
            .nth(1)
            .unwrap()
            .split("];")
            .next()
            .unwrap()
            .contains("user_id"));
        assert!(m.contains("protected $hidden = ['user_id']"));
        assert!(c.contains("->where('user_id', $this->owner($request))"));
        assert_eq!(c.matches("$this->owned($request, $id)").count(), 3);
        assert!(c.contains("$item->user_id = $owner"));
        assert!(c.contains("['bail', 'required', 'string', 'max:40']"));
        assert!(c.contains("['bail', 'sometimes', 'required', 'string', 'max:40']"));
        assert!(c.contains("['bail', 'sometimes', 'nullable', 'string', 'max:4096']"));
        assert!(c.contains("'between:-2147483648,2147483647'"));
        assert!(r.contains("middleware('auth:web')"));
        assert_eq!(r.matches("whereNumber('id')").count(), 3);
        assert_eq!(r.matches("Route::").count(), 6);
    }
    #[test]
    fn strict_decode_rejects_shape_duplicates_and_injection() {
        for raw in [
            r#"[]"#,
            r#"{"schema":1,"schema":1}"#,
            r#"{"model":"X","model":"Y"}"#,
            r#"{"schema":1,"model":"A","table":"a","slug":"a","migration":"2026_12_23_000001","fields":[["x","string",false,null]]}"#,
            r#"{"schema":1,"model":"A","table":"a","slug":"a","migration":"2026_12_23_000001","fields":[{"name":"x","name":"y","kind":"string","nullable":false}]}"#,
            r#"{"schema":1,"model":"A","table":"a","slug":"a","migration":"2026_12_23_000001","fields":[{"name":"x","kind":"string","nullable":false,"rule":"raw"}]}"#,
        ] {
            assert!(plan(raw.as_bytes()).is_err());
        }
        let mut v = spec();
        v["extra"] = json!("php");
        assert!(go(&v).is_err());
    }
    #[test]
    fn resource_and_field_validation_is_fail_closed() {
        for (k, values) in [
            (
                "model",
                vec![
                    "../Evil", "Class", "Model", "CON", "Request", "foo", "X;php", "User",
                ],
            ),
            ("table", vec!["users", "sessions", "a:b", "a__b", "../x"]),
            ("slug", vec!["../x", "nul", "a--b", "a/b", "--x"]),
            (
                "migration",
                vec![
                    "2026_02_29_000001",
                    "2026_01_01_240001",
                    "2026_01_01_000060",
                    "2026/01/01/000001",
                ],
            ),
        ] {
            for x in values {
                let mut v = spec();
                v[k] = json!(x);
                assert!(go(&v).is_err(), "{k} {x}")
            }
        }
        for x in [
            "user_id",
            "null",
            "true",
            "false",
            "id",
            "password",
            "api_token",
            "created_at",
            "x.y",
            "null",
            "a__b",
            "con",
            "user-id",
            "attributes",
        ] {
            let mut v = spec();
            v["fields"][0]["name"] = json!(x);
            assert!(go(&v).is_err(), "{x}");
        }
        let mut v = spec();
        v["fields"][1]["name"] = json!("title");
        assert!(go(&v).is_err());
        let mut v = spec();
        v["fields"][0]["max_length"] = json!(256);
        assert!(go(&v).is_err());
        let mut v = spec();
        v["fields"][2]["max_length"] = json!(10);
        assert!(go(&v).is_err());
        let mut v = spec();
        v["fields"] = json!([]);
        assert!(go(&v).is_err());
        assert!(plan(&vec![b' '; MAX_SPEC + 1]).is_err());
        assert!(timestamp_ok("2028_02_29_235959"));
    }
    #[test]
    fn emit_never_modifies_existing_output_and_hashes_match() {
        let d = tempfile::tempdir().unwrap();
        let b = go(&spec()).unwrap();
        let root = d.path().join("bundle");
        emit(&b, &root).unwrap();
        for f in &b.files {
            assert_eq!(fs::read_to_string(root.join(&f.path)).unwrap(), f.content);
        }
        let manifest = fs::read(root.join("tinybuilder-plan.json")).unwrap();
        assert!(emit(&b, &root).is_err());
        assert_eq!(
            fs::read(root.join("tinybuilder-plan.json")).unwrap(),
            manifest
        );
        let existing = d.path().join("original");
        fs::create_dir(&existing).unwrap();
        fs::write(existing.join("keep.txt"), "unchanged").unwrap();
        assert!(emit(&b, &existing).is_err());
        assert_eq!(
            fs::read_to_string(existing.join("keep.txt")).unwrap(),
            "unchanged"
        );
    }
}
