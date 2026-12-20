use super::*;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);
struct Fixture {
    root: PathBuf,
    index: String,
}

impl Fixture {
    fn new() -> Self {
        let root = env::temp_dir().join(format!(
            "tinybuilder-guidance-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        let mut index = String::new();
        for name in REQUIRED {
            index.push_str(&format!(
                "- [{name}](.agents/skills/{name}/SKILL.md): Skill.\n"
            ));
        }
        let fixture = Self { root, index };
        for doc in DOCS {
            fixture.write(doc, "# Guidance\n");
        }
        for name in REQUIRED {
            fixture.write(
                &format!("{SKILLS}/{name}/SKILL.md"),
                &format!(
                    "---\nname: {name}\ndescription: A reusable skill.\n---\n# Instructions\n"
                ),
            );
        }
        fixture.write("AGENTS.md", &fixture.index);
        fixture
    }

    fn write(&self, relative: &str, text: &str) {
        let path = self.root.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[test]
fn valid_repository() {
    let f = Fixture::new();
    assert!(validate(&f.root).is_empty());
}

#[test]
fn missing_required_skill() {
    let f = Fixture::new();
    let directory = f.root.join(SKILLS).join("tinybuilder-onboard");
    fs::remove_file(directory.join("SKILL.md")).unwrap();
    fs::remove_dir(directory).unwrap();
    assert!(validate(&f.root)
        .iter()
        .any(|e| e.contains("required skill missing")));
}

#[test]
fn malformed_frontmatter() {
    let f = Fixture::new();
    f.write(
        ".agents/skills/tinybuilder-onboard/SKILL.md",
        "# No metadata\n",
    );
    assert!(validate(&f.root).iter().any(|e| e.contains("frontmatter")));
}

#[test]
fn duplicate_name_and_invalid_description() {
    let f = Fixture::new();
    f.write(
        ".agents/skills/tinybuilder-onboard/SKILL.md",
        "---\nname: tinybuilder-release\ndescription: \n---\n# Body\n",
    );
    let errors = validate(&f.root);
    for need in [
        "directory mismatch",
        "duplicate skill name",
        "invalid single-line description",
    ] {
        assert!(errors.iter().any(|e| e.contains(need)), "{errors:?}");
    }
}

#[test]
fn index_coverage_and_uniqueness() {
    let f = Fixture::new();
    let rest = f.index.split_once('\n').unwrap().1;
    f.write(
        "AGENTS.md",
        &format!("{rest}{}\n", f.index.lines().last().unwrap()),
    );
    let errors = validate(&f.root);
    assert!(errors.iter().any(|e| e.contains("duplicate skill index")));
    assert!(errors.iter().any(|e| e.contains("skill not indexed")));
}

#[test]
fn links_fences_and_percent_encoding() {
    let f = Fixture::new();
    f.write("docs/with space.md", "# Existing\n");
    f.write(
        "docs/AGENT_GUIDE.md",
        "[existing](../AGENTS.md) [encoded](with%20space.md#heading)\n\
        [external](https://example.com/) [same](#heading) ![image](missing.png)\n\
        ~~~\n[example](absent.md)\n~~~\n",
    );
    assert!(validate(&f.root).is_empty());
    f.write(
        "docs/AGENT_GUIDE.md",
        "[broken](absent.md) [escape](../../outside.md)\n",
    );
    assert_eq!(
        validate(&f.root)
            .iter()
            .filter(|e| e.contains("invalid relative link"))
            .count(),
        2
    );
}
