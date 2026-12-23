mod common;

use common::{repo, tree, write};
use std::fs;
use std::path::Path;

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
        "records/tasks/d/0-999/0-99/d-1-first.md",
        "---\nid: \"D-1\"\nmilestone: \"M1\"\nstate: \"open\"\ntitle: \"First\"\nresult: [\"docs/later.md\"]\nnext: 1\n---\n# D-1 — First\n",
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

fn stale(root: &Path) -> Vec<String> {
    let (_, out) = repo(root, &["check"]);
    let mut lines: Vec<String> = out
        .lines()
        .filter(|l| l.contains("is stale"))
        .map(String::from)
        .collect();
    lines.sort();
    lines
}

fn remembered(root: &Path) -> String {
    repo(root, &["sql", "SELECT grp FROM lists_seen ORDER BY 1"]).1
}

fn settled() -> tempfile::TempDir {
    let dir = with_records();
    assert!(!stale(dir.path()).is_empty());
    repo(dir.path(), &["lists"]);
    assert!(stale(dir.path()).is_empty());
    dir
}

#[test]
fn a_clean_check_remembers_each_group_of_lists() {
    let dir = settled();
    let seen = remembered(dir.path());
    for group in ["milestones", "requests", "sessions"] {
        assert!(seen.contains(group), "{seen}");
    }
}

#[test]
fn a_hand_edited_list_is_stale_again_though_it_was_remembered() {
    let dir = settled();
    let root = dir.path();
    let path = root.join("records/tasks/m1-design.md");
    let text = fs::read_to_string(&path).expect("read");
    fs::write(&path, text.replace("First", "Fist")).expect("write");
    assert_eq!(stale(root).len(), 1);
    repo(root, &["lists"]);
    assert!(stale(root).is_empty());
}

#[test]
fn a_new_request_makes_only_the_request_lists_stale() {
    let dir = settled();
    let root = dir.path();
    write(
        root,
        "records/requests/2026/11/2026-11-30-2-t.md",
        "---\ndate: \"2026-11-30\"\norder: 2\n---\n## R-20261130-1 · 10:02\n\nSecond\n",
    );
    let found = stale(root);
    assert!(!found.is_empty());
    assert!(
        found.iter().all(|l| l.contains("records/requests")),
        "{found:?}"
    );
    repo(root, &["lists"]);
    assert!(stale(root).is_empty());
}

#[test]
fn a_task_result_that_appears_changes_the_task_lists() {
    let dir = settled();
    let root = dir.path();
    write(root, "docs/later.md", "# Later\n");
    let found = stale(root);
    assert!(
        found.iter().any(|l| l.contains("m1-design.md")),
        "{found:?}"
    );
    repo(root, &["lists"]);
    assert!(stale(root).is_empty());
}

#[test]
fn a_deleted_memory_gives_the_same_answers() {
    let dir = settled();
    let root = dir.path();
    fs::remove_dir_all(root.join(".index")).expect("remove");
    assert!(stale(root).is_empty());
    assert!(remembered(root).contains("requests"));
}

#[test]
fn a_second_lists_run_writes_nothing_and_a_new_session_rewrites_its_lists() {
    let dir = settled();
    let root = dir.path();
    assert!(repo(root, &["lists"]).1.contains("wrote 0 lists"));
    write(
        root,
        "records/sessions/2026/11/2026-11-30-2-t.md",
        "---\ndate: \"2026-11-30\"\norder: 2\ntitle: \"T\"\n---\n# 2026-11-30 — T\n\n## Now\n\nNext.\n",
    );
    assert!(!stale(root).is_empty());
    assert!(!repo(root, &["lists"]).1.contains("wrote 0 lists"));
    assert!(stale(root).is_empty());
}

#[test]
fn a_same_size_edit_with_the_old_time_is_still_stale() {
    let dir = settled();
    let root = dir.path();
    let path = root.join("records/tasks/m1-design.md");
    let text = fs::read_to_string(&path).expect("read");
    let backup = root.join("kept-time");
    fs::write(&backup, "x").expect("write");
    let touch = |from: &Path, to: &Path| {
        let ok = std::process::Command::new("touch")
            .arg("-r")
            .arg(from)
            .arg(to)
            .status()
            .expect("touch");
        assert!(ok.success());
    };
    touch(&path, &backup);
    fs::write(&path, text.replace("First", "Fisrt")).expect("write");
    touch(&backup, &path);
    assert_eq!(stale(root).len(), 1);
}
