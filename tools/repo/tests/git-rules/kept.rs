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
fn a_renumbered_rule_passes_with_a_renumber_line_naming_agents_md_only() {
    let dir = old_tree();
    let root = dir.path();
    write(
        root,
        "AGENTS.md",
        &AGENTS.replace("1. **One.**", "3. **One.**"),
    );
    assert_eq!(paths(&check(root, None, None)), ["AGENTS.md"]);
    let other = check(root, Some("x\n\nRenumber: docs/a.md\n"), None);
    assert_eq!(paths(&other), ["AGENTS.md"]);
    assert!(check(root, Some("x\n\nRenumber: AGENTS.md\n"), None).is_empty());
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
    git(root, &["add", "-A"]);
    assert_eq!(check(root, Some("D-1 Do it\n"), None).len(), 1);
    let path = "records/requests/2026-11-26-ask.md\n";
    let named = format!("D-1 Do it\n\nOwner-Approved: {path}");
    assert_eq!(check(root, Some(&named), None).len(), 1);
    crate::gate::recorded(
        root,
        "docs/owner-requests",
        "2026-11-26",
        "msg-20261126-1 · 09:00 · hook",
    );
    let approved = "D-1 Do it\n\nOwner-Approved: msg-20261126-1\n";
    assert!(check(root, Some(approved), None).is_empty());
}

#[test]
fn an_untracked_owner_file_does_not_block_a_commit_that_does_not_take_it() {
    let dir = old_tree();
    let root = dir.path();
    write(root, "human_review/dropped.md", "new thought\n");
    assert!(check(root, None, None).is_empty());
    assert!(check(root, Some("records: R-1\n"), None).is_empty());
    git(root, &["add", "human_review/dropped.md"]);
    let found = check(root, Some("records: R-1\n"), None);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].starts_with("human_review/dropped.md  S-10  "));
}

#[test]
fn a_partial_commit_of_a_record_passes_beside_an_owner_file_it_does_not_take() {
    let dir = old_tree();
    let root = dir.path();
    let script = format!(
        "#!/bin/sh\ni=\"${{GIT_INDEX_FILE:-}}\"; case \"$i\" in \"\"|/*) ;; *) i=\"$PWD/$i\";; esac\nenv -u GIT_DIR -u GIT_INDEX_FILE -u GIT_WORK_TREE -u GIT_PREFIX REPO_COMMIT_INDEX=\"$i\" {} check --message \"$1\" | grep -q '  S-10  ' && exit 1\nexit 0\n",
        env!("CARGO_BIN_EXE_repo")
    );
    write(root, ".git/hooks/commit-msg", &script);
    let hook = root.join(".git/hooks/commit-msg");
    fs::set_permissions(&hook, std::os::unix::fs::PermissionsExt::from_mode(0o755)).expect("chmod");
    write(root, "human_review/dropped.md", "new thought\n");
    write(root, "records/a.md", "a\n");
    git(root, &["add", "records/a.md"]);
    git(
        root,
        &["commit", "-q", "-m", "records: a", "--", "records/a.md"],
    );
    git(root, &["add", "human_review/dropped.md"]);
    assert!(!tries(
        root,
        &[
            "commit",
            "-q",
            "-m",
            "takes it",
            "--",
            "human_review/dropped.md"
        ]
    ));
}

fn tries(root: &std::path::Path, args: &[&str]) -> bool {
    std::process::Command::new("git")
        .args(args)
        .current_dir(root)
        .env_remove("REPO_COMMIT_INDEX")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@t")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@t")
        .output()
        .expect("git")
        .status
        .success()
}

fn counters_have_no_gap(root: &std::path::Path, file: &str, (first, grown): (&str, &str)) {
    let said = "the owner's words in a request changed or went; they never change";
    write(root, file, &grown.replace("R-20261130-2", "R-20261130-9"));
    let gaps = messages(&check(root, None, None));
    assert_eq!(gaps.len(), 7, "{gaps:?}");
    let all_gaps = gaps
        .iter()
        .all(|m| m.ends_with("a day's counters have no gap"));
    assert!(all_gaps, "{gaps:?}");
    let fake = format!("{first}\n## R-20261130-1 · 10:31\n\n```\ntwo\n```\n");
    write(root, file, &fake.replace("messages: 1", "messages: 2"));
    let twice = messages(&check(root, None, None));
    assert_eq!(twice.last().map(String::as_str), Some(said), "{twice:?}");
    let used = twice
        .iter()
        .any(|m| m.starts_with("R-20261130-1: used twice"));
    assert!(used, "{twice:?}");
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
    counters_have_no_gap(root, FILE, (first, &grown));
    write(root, FILE, &grown.replace("messages: 2", "messages: 3"));
    assert_eq!(messages(&check(root, None, None)), said);
}

fn s10_with_index(root: &std::path::Path, index: &std::path::Path) -> String {
    write(root, ".index/message.txt", "records: R-1\n");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_repo"))
        .args(["check", "--message"])
        .arg(root.join(".index/message.txt"))
        .current_dir(root)
        .env("REPO_COMMIT_INDEX", index)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output()
        .expect("run");
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| l.contains("  S-10  "))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn a_commit_index_from_another_repository_is_ignored_and_the_repos_own_is_read() {
    let foreign = old_tree();
    write(foreign.path(), "human_review/note.md", "edited\n");
    git(foreign.path(), &["add", "-A"]);
    let own = old_tree();
    let root = own.path();
    let ignored = s10_with_index(root, &foreign.path().join(".git/index"));
    assert_eq!(ignored, "", "{ignored}");
    write(root, "human_review/note.md", "edited here\n");
    git(root, &["add", "-A"]);
    let read = s10_with_index(root, &root.join(".git/index"));
    assert!(read.contains("human_review/note.md"), "{read}");
}
