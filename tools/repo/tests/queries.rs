mod common;

use common::{repo, tree, write};

fn seeded() -> tempfile::TempDir {
    let dir = tree();
    write(
        dir.path(),
        "tasks/d-9-go.md",
        "---\nid: \"D-9\"\n---\n# D-9 go\n",
    );
    write(dir.path(), "docs/a.md", "# A\n\nSee D-9.\n\nAgain D-9.\n");
    write(dir.path(), "tests/t.rs", "const X: &str = \"D-9\";\n");
    write(dir.path(), "src/lib.rs", "pub fn open() {}\n");
    write(dir.path(), "src/main.rs", "use crate::lib::open;\n");
    dir
}

#[test]
fn related_to_an_id_groups_a_file_and_hides_tests_until_all() {
    let dir = seeded();
    let (_, plain) = repo(dir.path(), &["related", "D-9"]);
    assert!(plain.contains("defined in   tasks/d-9-go.md:1"), "{plain}");
    assert!(plain.contains("docs/a.md:3  x2"), "{plain}");
    assert!(!plain.contains("tests/t.rs"), "{plain}");
    let (_, all) = repo(dir.path(), &["related", "D-9", "--all"]);
    assert!(all.contains("tests/t.rs:1"), "{all}");
}

#[test]
fn symbol_finds_a_rust_definition_and_its_importers() {
    let dir = seeded();
    let (_, out) = repo(dir.path(), &["symbol", "open"]);
    assert!(out.contains("defined in   src/lib.rs:1"), "{out}");
    assert!(out.contains("used in      src/main.rs:1"), "{out}");
}

#[test]
fn sql_answers_a_select_and_fails_on_a_write() {
    let dir = seeded();
    let (ok, out) = repo(dir.path(), &["sql", "select count(*) as n from symbols"]);
    assert!(ok && out == "n\n1\n", "{out}");
    let query = "select count(*) as n from symbols";
    let (ok, out) = repo(dir.path(), &["sql", query, "--json"]);
    assert!(ok && out.trim() == "{\"n\":1}", "{out}");
    assert!(!repo(dir.path(), &["sql", query, "--tsv"]).0);
    assert!(!repo(dir.path(), &["sql", "delete from files"]).0);
}
