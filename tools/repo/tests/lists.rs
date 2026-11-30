mod common;

use common::{repo, tree, write};
use std::fs;
use std::path::Path;
use std::process::Command;

fn with_records() -> tempfile::TempDir {
    let dir = tree();
    let root = dir.path();
    write(root, "records/requests/README.md", "# Requests\n\nIntro.\n");
    write(
        root,
        "records/requests/2026/11/2026-11-30-1-s.md",
        "---\ndate: \"2026-11-30\"\norder: 1\n---\n## R-20261130-1 · 10:02\n\nFirst | one\n",
    );
    write(root, "records/tasks/README.md", "# Tasks\n\nIntro.\n");
    write(root, "records/tasks/m1-design.md", "# M1\n\nIntro.\n");
    write(root, "records/tasks/done.md", "# Done\n\nIntro.\n");
    write(
        root,
        "records/tasks/m2-first-version.md",
        "# M2\n\nIntro.\n",
    );
    write(root, "records/tasks/later.md", "# L\n\nIntro.\n");
    write(
        root,
        "records/tasks/d-1-first.md",
        "---\nid: \"D-1\"\nmilestone: \"M1\"\nstate: \"open\"\ntitle: \"First\"\nresult: [\"docs/guide.md\"]\nnext: 1\n---\n# D-1 — First\n",
    );
    write(root, "docs/status.md", "# Status\n\nIntro.\n");
    write(root, "records/sessions/README.md", "# Log\n\nIntro.\n");
    write(
        root,
        "records/sessions/2026/11/2026-11-30-1-s.md",
        "---\ndate: \"2026-11-30\"\norder: 1\ntitle: \"S\"\n---\n# 2026-11-30 — S\n\n## Now\n\nSee [g](../../../../docs/guide.md).\n",
    );
    dir
}

fn stale_lines(root: &Path) -> Vec<String> {
    let (_, out) = repo(root, &["check"]);
    out.lines()
        .filter(|l| l.contains("is stale"))
        .map(String::from)
        .collect()
}

#[test]
fn lists_writes_each_list_once_and_a_second_run_changes_nothing() {
    let dir = with_records();
    let root = dir.path();
    assert!(!stale_lines(root).is_empty());
    assert!(repo(root, &["lists"]).1.contains("wrote 11 lists"));
    assert!(repo(root, &["lists"]).1.contains("wrote 0 lists"));
    assert!(stale_lines(root).is_empty());
    let tasks = fs::read_to_string(root.join("records/tasks/m1-design.md")).expect("read");
    assert!(
        tasks.contains("- [ ] **[D-1](d-1-first.md)** First → [guide.md](../../docs/guide.md)")
    );
    let status = fs::read_to_string(root.join("docs/status.md")).expect("read");
    assert!(status.contains("See [g](guide.md)."), "{status}");
    assert!(
        status.contains("1. [D-1](../records/tasks/d-1-first.md) First"),
        "{status}"
    );
}

fn git(root: &Path, args: &[&str]) {
    let ok = Command::new("git")
        .args(args)
        .current_dir(root)
        .env_remove("GIT_DIR")
        .env_remove("GIT_INDEX_FILE")
        .status()
        .expect("git")
        .success();
    assert!(ok, "git {args:?}");
}

#[test]
fn a_work_branch_leaves_the_record_lists_to_main() {
    let dir = with_records();
    let root = dir.path();
    repo(root, &["lists"]);
    write(
        root,
        "records/requests/README.md",
        "# Requests\n\nChanged.\n",
    );
    write(root, "docs/adr/README.md", "# ADRs\n\nIntro.\n");
    git(root, &["init", "-q", "-b", "feature/d-1-first"]);
    let on_work = stale_lines(root);
    assert_eq!(on_work.len(), 1, "{on_work:?}");
    assert!(on_work[0].starts_with("docs/adr/README.md"));
    git(root, &["checkout", "-q", "-b", "main"]);
    assert_eq!(stale_lines(root).len(), 2);
}
