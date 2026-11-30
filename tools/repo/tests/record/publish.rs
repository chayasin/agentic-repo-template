use crate::common::write;
use crate::support::*;
use std::fs;
use std::path::Path;

fn inbox_files(root: &Path) -> usize {
    fs::read_dir(root.join(".git/repo-inbox"))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_file())
        .count()
}

#[test]
fn a_repo_with_no_commit_refuses_and_keeps_every_record_file() {
    let dir = crate::common::tree();
    let root = dir.path();
    write(root, "records/tasks/README.md", "# Tasks\n\nIntro.\n");
    write(root, "records/requests/README.md", "# Requests\n\nIntro.\n");
    write(root, "docs/status.md", "# Status\n\nIntro.\n");
    git(root, &["init", "-q", "-b", "main"]);
    let why = fails(root, &["task", "M1", "first"]);
    assert!(why.contains("first commit"), "{why}");
    assert!(root.join("records/tasks/README.md").exists());
    assert!(root.join("records/requests/README.md").exists());
    assert!(root.join("docs/status.md").exists());
}

#[test]
fn the_first_want_maps_requirements_in_the_records_readme() {
    let dir = records();
    let root = dir.path();
    write(
        root,
        "records/README.md",
        "# Records\n\n| Folder | Holds |\n|---|---|\n| [requests/](requests/README.md) | r |\n| [questions/](questions/README.md) | q |\n| [tasks/](tasks/README.md) | t |\n| [sessions/](sessions/README.md) | s |\n",
    );
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "map"]);
    let made = run(root, &["request"], Some("add an export button"));
    let name = written(&text(&made.stdout));
    let id = format!(
        "R-{}-1",
        name.rsplit('/').next().expect("n")[..10].replace('-', "")
    );
    ok(root, &["want", "An export button", &id, "--area", "report"]);
    let map = fs::read_to_string(root.join("records/README.md")).expect("map");
    assert!(
        map.contains("[requirements/](requirements/README.md)"),
        "{map}"
    );
    assert!(root.join("records/requirements/README.md").exists());
    let out = run(root, &["check"], None);
    let said = format!("{}{}", text(&out.stdout), text(&out.stderr));
    assert!(!said.contains("records/requirements"), "{said}");
    assert_eq!(git(root, &["status", "--porcelain"]), "");
}

#[test]
fn a_notification_or_other_machine_prompt_is_not_captured() {
    let dir = records();
    let root = dir.path();
    for prompt in [
        "<task-notification>done</task-notification>",
        "  <system-reminder>x</system-reminder>",
        "<command-name>/clear</command-name>",
    ] {
        let json = format!("{{\"session_id\":\"s\",\"prompt\":{prompt:?}}}");
        let out = run(root, &["capture"], Some(&json));
        assert!(out.status.success());
    }
    assert_eq!(inbox_files(root), 0);
    run(
        root,
        &["capture"],
        Some(r#"{"session_id":"s","prompt":"hello"}"#),
    );
    assert_eq!(inbox_files(root), 1);
}

fn unborn() -> tempfile::TempDir {
    let dir = crate::common::tree();
    let root = dir.path();
    write(root, "records/tasks/README.md", "# Tasks\n\nIntro.\n");
    write(root, "records/requests/README.md", "# Requests\n\nIntro.\n");
    write(root, "docs/status.md", "# Status\n\nIntro.\n");
    git(root, &["init", "-q", "-b", "main"]);
    dir
}

fn nothing_changed(root: &Path, inbox: usize) {
    assert_eq!(inbox_files(root), inbox);
    assert!(root.join("records/requests/README.md").exists());
    assert!(root.join("records/tasks/README.md").exists());
    assert!(
        git(root, &["status", "--porcelain", "--untracked-files=all"])
            .contains("records/requests/README.md")
    );
    assert!(!root.join(".git/refs/heads/main").exists());
}

#[test]
fn request_on_a_repo_with_no_commit_refuses_and_stores_nothing() {
    let dir = unborn();
    let root = dir.path();
    let out = run(root, &["request"], Some("hello"));
    assert!(!out.status.success());
    assert!(
        text(&out.stderr).contains("first commit"),
        "{}",
        text(&out.stderr)
    );
    nothing_changed(root, 0);
}

#[test]
fn task_with_an_inbox_waiting_on_a_repo_with_no_commit_refuses_and_keeps_the_inbox() {
    let dir = unborn();
    let root = dir.path();
    run(
        root,
        &["capture"],
        Some(r#"{"session_id":"s","prompt":"hello"}"#),
    );
    assert_eq!(inbox_files(root), 1);
    let why = fails(root, &["task", "M1", "first"]);
    assert!(why.contains("first commit"), "{why}");
    nothing_changed(root, 1);
}
