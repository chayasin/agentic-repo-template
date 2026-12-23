mod common;

use common::{repo, tree, write};

fn seeded() -> tempfile::TempDir {
    let dir = tree();
    write(
        dir.path(),
        "records/tasks/d/d-9-go.md",
        "---\nid: \"D-9\"\nstate: \"claimed\"\nresult: [\"src/lib.rs\"]\nfrom: [\"R-20261130-2\"]\n---\n# D-9 go\n\nDo it.\n",
    );
    write(
        dir.path(),
        "records/requests/2026/11/2026-11-30-1-x.md",
        "---\ndate: \"2026-11-30\"\nmessages: 2\n---\n# x\n\n## R-20261130-1 · 10:00\n\n```\nnot this\n```\n\n## R-20261130-2 · 10:05\n\n```\nMake it blue.\n```\n",
    );
    write(dir.path(), "src/lib.rs", "pub fn open() {}\n");
    write(dir.path(), "docs/a.md", "# A\n\nSee D-9.\n");
    write(
        dir.path(),
        "docs/roles/docs.md",
        "---\nname: docs\ndescription: Writes a doc.\nmodel: sonnet\nreads: [docs/conventions/docs.md, docs/design/h.md]\nreadsWhen: { \"files move\": [docs/workflow/w.md] }\n---\n# docs\n\n- Move by just move.\n",
    );
    write(
        dir.path(),
        "docs/roles/reviewer.md",
        "---\nname: reviewer\ndescription: Reviews.\nmodel: opus\nreads: [docs/conventions/r.md]\n---\n# reviewer\n",
    );
    dir
}

fn has(out: &str, wants: &[&str]) {
    for want in wants {
        assert!(out.contains(want), "{want}: {out}");
    }
}

#[test]
fn context_prints_the_task_the_message_and_related_files() {
    let dir = seeded();
    let (ok, out) = repo(dir.path(), &["context", "D-9", "docs"]);
    assert!(ok, "{out}");
    has(&out, &["# D-9 go", "R-20261130-2", "Make it blue."]);
    has(&out, &["docs/a.md", "src/lib.rs"]);
    assert!(!out.contains("not this"), "{out}");
}

#[test]
fn context_prints_the_role_list_and_the_limits() {
    let dir = seeded();
    let (_, out) = repo(dir.path(), &["context", "D-9", "docs"]);
    has(&out, &["docs/conventions/docs.md", "docs/design/h.md"]);
    has(&out, &["docs/workflow/w.md", "human_review/"]);
}

#[test]
fn context_without_a_role_skips_the_list_and_an_unknown_id_fails() {
    let dir = seeded();
    let (ok, out) = repo(dir.path(), &["context", "D-9"]);
    assert!(ok && !out.contains("docs/design/h.md"), "{out}");
    let (ok, _) = repo(dir.path(), &["context", "D-99"]);
    assert!(!ok);
}

#[test]
fn an_unknown_role_names_the_role_files_and_prints_nothing() {
    let dir = seeded();
    for name in ["code-review", "nobody"] {
        let (ok, out) = repo(dir.path(), &["context", "D-9", name]);
        assert!(!ok && out.is_empty(), "{name}: {out}");
    }
}

#[test]
fn the_reading_list_and_the_brief_come_from_the_role_file() {
    let dir = seeded();
    let (ok, out) = repo(dir.path(), &["context", "D-9", "docs"]);
    assert!(ok, "{out}");
    has(
        &out,
        &[
            "## brief: docs (docs/roles/docs.md)\n- Move by just move.\n",
            "read      docs/conventions/docs.md\nread      docs/design/h.md\n",
            "if needed docs/workflow/w.md  (files move)",
        ],
    );
    let (ok, out) = repo(dir.path(), &["context", "D-9", "reviewer"]);
    assert!(
        ok && out.contains("read      docs/conventions/r.md"),
        "{out}"
    );
    assert!(!out.contains("docs/design/h.md"), "{out}");
}

#[test]
fn a_short_message_id_is_not_found_and_does_not_panic() {
    let dir = seeded();
    write(
        dir.path(),
        "records/tasks/d/d-8-x.md",
        "---\nid: \"D-8\"\nfrom: [\"R-2026\"]\n---\n# D-8 x\n",
    );
    let (ok, out) = repo(dir.path(), &["context", "D-8"]);
    assert!(ok && out.contains("(not found)"), "{out}");
}

#[test]
fn related_hides_generated_lists_the_task_itself_and_caps_each_block() {
    let dir = seeded();
    write(dir.path(), "docs/README.md", "# D\n\nD-9\n");
    write(dir.path(), "records/tasks/m1.md", "# M\n\nD-9\n");
    for n in 0..12 {
        write(dir.path(), &format!("docs/n{n}.md"), "# N\n\nD-9\nD-9\n");
    }
    let (_, out) = repo(dir.path(), &["context", "D-9"]);
    assert!(
        !out.contains("docs/README.md") && !out.contains("m1.md"),
        "{out}"
    );
    assert!(!out.contains("docs/a.md:"), "{out}");
    assert!(out.contains("+3 more"), "{out}");
    let related = out.split("## related").nth(1).expect("related");
    assert!(!related.contains("d-9-go.md"), "{out}");
}
