use crate::fixtures::{OLD_REQUEST, check, messages, old_tree, paths};
use crate::support::{AGENTS, commit, git, write};
use std::fs;

#[test]
fn an_unchanged_tree_passes_and_a_changed_request_a_deleted_adr_and_a_renumbered_rule_fail() {
    let dir = old_tree();
    let root = dir.path();
    write(
        root,
        OLD_REQUEST,
        "---\nsummary: \"a header\"\n---\nthe words\n",
    );
    assert!(check(root, None, None).is_empty());
    write(root, OLD_REQUEST, "reworded\n");
    fs::remove_file(root.join("docs/adr/0001-one-thing.md")).expect("rm");
    write(
        root,
        "AGENTS.md",
        &AGENTS.replace("1. **One.**", "3. **One.**"),
    );
    assert_eq!(
        paths(&check(root, None, None)),
        [OLD_REQUEST, "docs/adr/0001-one-thing.md", "AGENTS.md"]
    );
}

#[test]
fn a_task_that_went_or_moved_fails() {
    let dir = old_tree();
    let root = dir.path();
    fs::remove_file(root.join("tasks/d-1-one.md")).expect("rm");
    write(root, "tasks/d-1-renamed.md", "task\n");
    assert_eq!(
        messages(&check(root, None, None)),
        ["a task went or moved; a task's file stays, so drop it instead"]
    );
}

#[test]
fn a_session_that_went_fails() {
    let dir = old_tree();
    let root = dir.path();
    fs::remove_file(root.join("records/sessions/2026-11/2026-11-26-one.md")).expect("rm");
    assert_eq!(
        messages(&check(root, None, None)),
        ["a session went or moved; the log is kept"]
    );
}

#[test]
fn a_branch_ignores_records_that_reached_main_after_it_left() {
    let dir = old_tree();
    let root = dir.path();
    git(root, &["checkout", "-qb", "feature/d-1-one"]);
    git(root, &["checkout", "-q", "main"]);
    write(
        root,
        "docs/owner-requests/2026-11-27-later.md",
        "later words\n",
    );
    commit(root, "records: a later request");
    git(root, &["checkout", "-q", "feature/d-1-one"]);
    assert!(check(root, None, None).is_empty());
    fs::remove_file(root.join(OLD_REQUEST)).expect("rm");
    assert_eq!(paths(&check(root, None, None)), [OLD_REQUEST]);
}

#[test]
fn a_change_in_the_owners_folder_needs_an_owner_approved_line() {
    let dir = old_tree();
    let root = dir.path();
    write(root, "human_review/note.md", "edited\n");
    let found = check(root, None, None);
    assert_eq!(found.len(), 1);
    assert!(
        found[0].starts_with("human_review/note.md  S-10  "),
        "{found:?}"
    );
    let approved = "D-1 Do it\n\nOwner-Approved: records/requests/2026-11-26-ask.md\n";
    assert!(check(root, Some(approved), None).is_empty());
}

#[test]
fn a_session_requests_file_may_grow_by_whole_sections_only() {
    const FILE: &str = "records/requests/2026/11/2026-11-30-1-work.md";
    let first = "---\ndate: \"2026-11-30\"\norder: 1\nmessages: 1\n---\n## R-20261130-1 · 10:02\n\n```\none\n```\n";
    let dir = crate::support::committed(&crate::support::new_settings(), &[(FILE, first)]);
    let root = dir.path();
    let grown = format!("{first}\n## R-20261130-2 · 10:31\n\n```\ntwo\n```\n")
        .replace("messages: 1", "messages: 2");
    write(root, FILE, &grown);
    assert!(check(root, None, None).is_empty());
    let said = ["the owner's words in a request changed or went; they never change"];
    write(root, FILE, &first.replace("one", "uno"));
    assert_eq!(messages(&check(root, None, None)), said);
    write(
        root,
        FILE,
        &format!("{first}more words after the last message\n"),
    );
    assert_eq!(messages(&check(root, None, None)), said);
    write(
        root,
        FILE,
        &first
            .replace("```\n", "```\nmore\n")
            .replacen("more\n", "", 1),
    );
    assert_eq!(messages(&check(root, None, None)), said);
    write(root, FILE, &grown.replace("messages: 2", "messages: 0"));
    assert_eq!(messages(&check(root, None, None)), said);
    write(root, FILE, &grown.replace("R-20261130-2", "R-20261130-9"));
    assert!(check(root, None, None).is_empty());
    let fake = format!("{first}\n## R-20261130-1 · 10:31\n\n```\ntwo\n```\n");
    write(root, FILE, &fake.replace("messages: 1", "messages: 2"));
    assert_eq!(messages(&check(root, None, None)), said);
    write(root, FILE, &grown.replace("messages: 2", "messages: 3"));
    assert_eq!(messages(&check(root, None, None)), said);
}
