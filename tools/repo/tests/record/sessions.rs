use crate::common::write;
use crate::support::*;
use std::fs;

#[test]
fn a_session_carries_the_last_now_and_a_bad_slug_is_refused() {
    let dir = records();
    let root = dir.path();
    let first = written(&ok(root, &["session", "first", "The first"]));
    let file = root.join(&first);
    let text = fs::read_to_string(&file).expect("read");
    assert!(
        text.contains("## Now\n\nFilling in the template: D-1.\n"),
        "{text}"
    );
    let edited = text.replace(
        "## Now\n\nFilling in the template: D-1.\n",
        "## Now\n\nSee [g](../../../docs/guide.md).\n",
    );
    fs::write(&file, edited).expect("edit");
    git(root, &["commit", "-qam", "edit"]);
    let second = written(&ok(root, &["session", "second", "The second"]));
    assert_eq!(
        subject(root),
        format!(
            "records: session {} opened",
            second
                .rsplit('/')
                .next()
                .expect("n")
                .trim_end_matches(".md")
        )
    );
    let body = fs::read_to_string(root.join(&second)).expect("read");
    assert!(body.contains("order: 2\n"), "{body}");
    assert!(
        body.contains("## Now\n\nSee [g](../../../docs/guide.md).\n"),
        "{body}"
    );
    let month = first.rsplit_once('/').expect("month").0;
    assert!(root.join(month).join("README.md").exists());
    assert!(fails(root, &["session", "Bad Slug", "x"]).contains("lowercase"));
}

#[test]
fn an_adr_is_written_on_a_branch_and_commits_nothing() {
    let dir = records();
    let root = dir.path();
    git(root, &["checkout", "-q", "-b", "docs/x"]);
    let out = ok(root, &["adr", "Lists are generated"]);
    assert_eq!(out.trim(), "wrote docs/adr/0001-lists-are-generated.md");
    let file = fs::read_to_string(root.join("docs/adr/0001-lists-are-generated.md")).expect("read");
    assert!(
        file.contains("id: \"ADR-0001\"\nstatus: \"proposed\"\ndate: \""),
        "{file}"
    );
    assert!(
        file.contains("status_note: \"\"\namends: []\n---\n# ADR-0001 — Lists are generated\n")
    );
    let list = fs::read_to_string(root.join("docs/adr/README.md")).expect("list");
    assert!(
        list.contains("| [0001](0001-lists-are-generated.md) | Lists are generated | proposed |"),
        "{list}"
    );
    assert_eq!(subject(root), "base");
    assert!(git(root, &["status", "--porcelain"]).contains("docs/adr/0001"));
    assert_eq!(
        git(root, &["diff", "--stat", "--", "records", "docs/status.md"]),
        ""
    );
}

#[test]
fn a_record_command_is_refused_off_main_or_with_uncommitted_changes() {
    let dir = records();
    let root = dir.path();
    write(root, "docs/guide.md", "# Guide changed\n");
    assert!(fails(root, &["ask", "Why"]).contains("uncommitted"));
    git(root, &["checkout", "-q", "docs/guide.md"]);
    git(root, &["checkout", "-q", "-b", "feature/x"]);
    assert!(fails(root, &["ask", "Why"]).contains("main checkout"));
    assert!(fails(root, &["task", "M1"]).contains("usage:"));
    assert_eq!(subject(root), "base");
}

#[test]
fn an_adr_is_refused_on_main() {
    let dir = records();
    let root = dir.path();
    let said = fails(root, &["adr", "Not here"]);
    assert!(said.contains("just start <ID> docs"), "{said}");
    assert!(!root.join("docs/adr/0001-not-here.md").exists());
}
