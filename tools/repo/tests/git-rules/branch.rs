use crate::support::{all_lines, check, commit, committed, git, new_settings, write};

fn tree() -> tempfile::TempDir {
    committed(
        &new_settings(),
        &[
            ("records/tasks/d-1-one.md", "task\n"),
            ("records/requests/2026-11-26-ask.md", "words\n"),
        ],
    )
}

fn on(root: &std::path::Path, branch: &str) {
    git(root, &["checkout", "-qb", branch]);
}

#[test]
fn main_and_a_work_branch_with_a_task_pass() {
    let dir = tree();
    let root = dir.path();
    assert!(check(root, None, None).is_empty());
    on(root, "feature/d-1-one");
    write(root, "tools/x.rs", "fn main() {}\n");
    commit(root, "code");
    assert!(check(root, None, None).is_empty());
}

#[test]
fn a_branch_outside_the_convention_fails() {
    let dir = tree();
    on(dir.path(), "my-branch");
    assert_eq!(
        check(dir.path(), None, None),
        ["my-branch  S-14  the branch name is not in the convention (docs/workflow/branches.md)"]
    );
}

#[test]
fn a_work_branch_naming_no_task_fails() {
    let dir = tree();
    on(dir.path(), "fix/d-9-nothing");
    assert_eq!(
        check(dir.path(), None, None),
        ["fix/d-9-nothing  S-14  the branch names D-9, and no such task exists"]
    );
}

#[test]
fn a_work_branch_that_writes_records_fails_whether_committed_or_not() {
    let dir = tree();
    let root = dir.path();
    on(root, "docs/d-1-one");
    write(root, "records/tasks/d-1-one.md", "changed\n");
    commit(root, "record");
    write(root, "records/questions/q.md", "new\n");
    let found = check(root, None, None);
    let message = "a work branch never writes records; the main checkout does (ADR-0006)";
    assert_eq!(
        found,
        [
            format!("records/tasks/d-1-one.md  S-14  {message}"),
            format!("records/questions/q.md  S-14  {message}"),
        ]
    );
}

#[test]
fn a_hotfix_branch_is_measured_against_its_release_line() {
    let dir = tree();
    let root = dir.path();
    git(root, &["branch", "release/1.0"]);
    on(root, "hotfix/1.0/d-1-one");
    write(root, "records/tasks/d-1-one.md", "changed\n");
    commit(root, "record");
    assert_eq!(check(root, None, None).len(), 1);
}

#[test]
fn a_detached_checkout_takes_its_branch_from_github_head_ref() {
    let dir = tree();
    let root = dir.path();
    git(root, &["checkout", "-q", "--detach"]);
    assert!(check(root, None, None).is_empty());
    let found = check(root, None, Some("my-branch"));
    assert_eq!(found.len(), 1);
    assert!(found[0].starts_with("my-branch  S-14  "), "{found:?}");
}

#[test]
fn a_work_branch_leaves_a_record_list_s_broken_link_to_main() {
    let dir = tree();
    let root = dir.path();
    write(
        root,
        "records/tasks/done.md",
        "# Done\n\n- [gone](../../tools/gone.rs)\n",
    );
    commit(root, "a list");
    let broken = |root: &std::path::Path| {
        all_lines(root)
            .into_iter()
            .filter(|l| l.starts_with("records/tasks/done.md:3  S-6"))
            .count()
    };
    assert_eq!(broken(root), 1);
    on(root, "feature/d-1-one");
    assert_eq!(broken(root), 0);
}
