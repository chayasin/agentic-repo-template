mod common;

use common::{tree, write};
use std::fs;
use std::path::Path;
use std::process::{Command, Output};

fn neutral(command: &mut Command) -> &mut Command {
    command
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@t")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@t")
        .env_remove("REPO_COMMIT_INDEX")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
}

fn git(root: &Path, args: &[&str]) -> String {
    let out = neutral(Command::new("git").args(args).current_dir(root))
        .output()
        .expect("git");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn move_to_dates(root: &Path, args: &[&str]) -> Output {
    let mut all = vec!["move-to-dates"];
    all.extend(args);
    neutral(
        Command::new(env!("CARGO_BIN_EXE_repo"))
            .args(all)
            .current_dir(root),
    )
    .output()
    .expect("run")
}

fn said(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

fn read(root: &Path, path: &str) -> String {
    fs::read_to_string(root.join(path)).unwrap_or_default()
}

fn task(id: &str, extra: &str, title: &str) -> String {
    format!(
        "---\nid: \"{id}\"\nmilestone: \"M1\"\nstate: \"open\"\ntitle: \"{title}\"\nresult: \"\"\nfrom: [\"R-20261130-1\"]\n{extra}opened: \"2026-12-18\"\n---\n# {id} — {title}\n"
    )
}

fn records(root: &Path) {
    write(root, ".gitignore", ".index/\n");
    for list in ["README", "m1-design", "m2-first-version", "later"] {
        write(root, &format!("records/tasks/{list}.md"), "# L\n\nIntro.\n");
    }
    write(
        root,
        "records/questions/README.md",
        "# Questions\n\nIntro.\n",
    );
    let old = "records/tasks/d/0-999/0-99";
    let extra = "parent: \"D-2\"\nblocked_by: [\"Q-1\", \"D-3\"]\n";
    write(
        root,
        &format!("{old}/d-2-the-goal.md"),
        &task("D-2", "", "The goal"),
    );
    let part = task("D-4", extra, "A part")
        .replace(
            "result: \"\"",
            &format!("result: [\"{old}/d-3-first.md\", \"D-3 done\"]"),
        )
        .replace("[\"R-20261130-1\"]", "[\"R-20261130-1\", \"D-3\"]");
    write(root, &format!("{old}/d-4-a-part.md"), &part);
    write(
        root,
        &format!("{old}/d-3-first.md"),
        &task("D-3", "", "First"),
    );
    write(
        root,
        "records/tasks/b/0-999/0-99/b-3-built.md",
        &task("B-3", "", "Built"),
    );
}

fn fixture() -> tempfile::TempDir {
    let dir = tree();
    let root = dir.path();
    records(root);
    write(
        root,
        "records/questions/0-999/0-99/q-1-which.md",
        "---\nid: \"Q-1\"\ntitle: \"Which\"\nstate: \"open\"\nasked: \"2026-11-30\"\n---\n# Q-1 — Which\n",
    );
    write(
        root,
        "docs/note.md",
        "See [the goal](../records/tasks/d/0-999/0-99/d-2-the-goal.md).\n",
    );
    git(root, &["init", "-q", "-b", "main"]);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "x"]);
    dir
}

#[test]
fn headers_take_the_word_id_and_keep_the_old_one_as_alias() {
    let dir = fixture();
    let root = dir.path();
    let out = move_to_dates(root, &[]);
    assert!(out.status.success(), "{}", said(&out));
    let goal = read(root, "records/tasks/2026/12/goal-2-the-goal.md");
    assert!(goal.contains("\nkind: \"goal\""), "{goal}");
    assert!(goal.contains("id: \"goal-2\"\nalias: \"D-2\"\n"), "{goal}");
    assert!(goal.contains("from: [\"msg-20261130-1\"]") && goal.contains("# goal-2 — The goal"));
    let question = read(root, "records/questions/2026/11/question-1-which.md");
    assert!(question.contains("id: \"question-1\"\n") && question.contains("# question-1 — Which"));
}

#[test]
fn parent_blocked_by_result_and_from_follow_to_the_new_ids() {
    let dir = fixture();
    let root = dir.path();
    move_to_dates(root, &[]);
    let part = read(root, "records/tasks/2026/12/design-4-a-part.md");
    assert!(part.contains("parent: \"goal-2\""), "{part}");
    assert!(
        part.contains("blocked_by: [\"question-1\", \"design-3\"]"),
        "{part}"
    );
    assert!(part.contains("kind: \"design\""));
    assert!(
        part.contains("result: [\"records/tasks/2026/12/design-3-first.md\", \"design-3 done\"]"),
        "{part}"
    );
    assert!(
        part.contains("from: [\"msg-20261130-1\", \"design-3\"]"),
        "{part}"
    );
}

#[test]
fn files_move_links_follow_lists_are_rebuilt_in_one_commit() {
    let dir = fixture();
    let root = dir.path();
    move_to_dates(root, &[]);
    assert!(read(root, "docs/note.md").contains("(../records/tasks/2026/12/goal-2-the-goal.md)"));
    assert!(!root.join("records/tasks/d").exists());
    assert!(!root.join("records/questions/0-999").exists());
    assert!(read(root, "records/tasks/m1-design.md").contains("2026/12/goal-2-the-goal.md"));
    assert_eq!(git(root, &["rev-list", "--count", "HEAD"]).trim(), "2");
    assert!(git(root, &["log", "-1", "--format=%B"]).contains("\nTree-Move: D-100"));
    assert!(git(root, &["status", "--porcelain"]).is_empty());
}

#[test]
fn a_number_two_letters_shared_is_given_once_and_the_old_id_stays_in_alias() {
    let dir = fixture();
    let root = dir.path();
    write(root, "kinds.txt", "D-3 docs\nB-3 fix\n");
    let out = move_to_dates(root, &["--map", "kinds.txt"]);
    assert!(!out.status.success(), "a dirty tree is refused");
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "map"]);
    let out = move_to_dates(root, &["--map", "kinds.txt"]);
    assert!(out.status.success(), "{}", said(&out));
    let built = read(root, "records/tasks/2026/12/fix-5-built.md");
    assert!(built.contains("id: \"fix-5\"\nalias: \"B-3\"\n"), "{built}");
    assert!(read(root, "records/tasks/2026/12/docs-3-first.md").contains("alias: \"D-3\""));
}

#[test]
fn a_dry_run_changes_nothing_and_a_second_run_finds_nothing_to_move() {
    let dir = fixture();
    let root = dir.path();
    let out = move_to_dates(root, &["--dry-run"]);
    assert!(
        said(&out).contains("dry run: 5 records would move")
            && said(&out).contains("kinds chosen: design 2, feat 1, goal 1")
            && said(&out).contains("renumbered: B-3 -> feat-5"),
        "{}",
        said(&out)
    );
    assert!(git(root, &["status", "--porcelain"]).is_empty());
    assert!(
        root.join("records/tasks/d/0-999/0-99/d-2-the-goal.md")
            .exists()
    );
    move_to_dates(root, &[]);
    let again = move_to_dates(root, &[]);
    assert!(said(&again).contains("nothing to move"));
    assert_eq!(git(root, &["rev-list", "--count", "HEAD"]).trim(), "2");
}

#[test]
fn it_refuses_off_main_and_a_kind_nobody_has() {
    let dir = fixture();
    let root = dir.path();
    write(root, "kinds.txt", "D-3 nonsense\n");
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "map"]);
    let out = move_to_dates(root, &["--map", "kinds.txt"]);
    assert!(said(&out).contains("no kind nonsense"), "{}", said(&out));
    git(root, &["checkout", "-q", "-b", "other"]);
    let out = move_to_dates(root, &[]);
    assert!(
        said(&out).contains("the move runs on main"),
        "{}",
        said(&out)
    );
    assert!(
        root.join("records/tasks/d/0-999/0-99/d-2-the-goal.md")
            .exists()
    );
}

fn requirement() -> String {
    "---\nid: \"req-1\"\ntitle: \"A button\"\nstate: \"wanted\"\narea: \"report\"\n---\n# req-1 — A button\n\n## Now\nA button\n\n## History\n- 2026-11-30 · msg-20261130-1 · added · A button\n".to_owned()
}

#[test]
fn a_requirement_under_its_area_folder_moves_to_its_first_events_day_and_the_area_gets_a_page() {
    let dir = fixture();
    let root = dir.path();
    write(
        root,
        "records/requirements/report/req-1-a-button.md",
        &requirement(),
    );
    write(root, "records/requirements/report/README.md", "# Report\n");
    write(
        root,
        "docs/req.md",
        "See [it](../records/requirements/report/req-1-a-button.md) and [the area](../records/requirements/report/README.md).\n",
    );
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "req"]);
    let out = move_to_dates(root, &[]);
    assert!(out.status.success(), "{}", said(&out));
    let moved = "records/requirements/2026/11/req-1-a-button.md";
    assert_eq!(read(root, moved), requirement());
    assert!(!root.join("records/requirements/report").exists());
    let doc = read(root, "docs/req.md");
    assert!(doc.contains(&format!("(../{moved})")), "{doc}");
    assert!(doc.contains("(../records/requirements/report.md)"), "{doc}");
    let area = read(root, "records/requirements/report.md");
    assert!(
        area.contains("[req-1](2026/11/req-1-a-button.md) wanted"),
        "{area}"
    );
    assert!(read(root, "records/requirements/2026/11/README.md").contains("1 requirement"));
    let again = move_to_dates(root, &[]);
    assert!(said(&again).contains("nothing to move"), "{}", said(&again));
}

fn only_requirements() -> tempfile::TempDir {
    let dir = tree();
    let root = dir.path();
    write(root, ".gitignore", ".index/\n");
    write(
        root,
        "records/requirements/report/req-1-a-button.md",
        &requirement(),
    );
    write(root, "records/requirements/report/README.md", "# Report\n");
    git(root, &["init", "-q", "-b", "main"]);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "x"]);
    dir
}

#[test]
fn a_move_of_only_requirements_prints_no_kinds_line_and_passes_s_15_with_its_tree_move_line() {
    let dir = only_requirements();
    let root = dir.path();
    let out = move_to_dates(root, &["--dry-run"]);
    assert!(
        said(&out).contains("dry run: 1 records would move"),
        "{}",
        said(&out)
    );
    assert!(!said(&out).contains("kinds chosen"), "{}", said(&out));
    let out = move_to_dates(root, &[]);
    assert!(out.status.success(), "{}", said(&out));
    git(root, &["reset", "-q", "--soft", "HEAD~1"]);
    let message = "D-100 move\n\nTree-Move: D-100\n";
    assert_eq!(hook_lines(root, message, "a requirement's file went"), "");
    let without = hook_lines(root, "D-100 move\n", "a requirement's file went");
    assert!(without.contains("a requirement's file went"), "{without}");
}

#[test]
fn a_moved_requirement_whose_history_changed_is_still_refused_with_the_tree_move_line() {
    let dir = only_requirements();
    let root = dir.path();
    move_to_dates(root, &[]);
    git(root, &["reset", "-q", "--soft", "HEAD~1"]);
    let path = "records/requirements/2026/11/req-1-a-button.md";
    let edited = read(root, path).replace("added · A button", "added · A big button");
    fs::write(root.join(path), edited).expect("write");
    git(root, &["add", "-A"]);
    let said = hook_lines(
        root,
        "D-100 move\n\nTree-Move: D-100\n",
        "a requirement's file went",
    );
    assert!(said.contains("a requirement's file went"), "{said}");
}

fn hook_check(root: &Path, message: &str) -> String {
    hook_lines(root, message, "  S-9  ")
}

fn hook_lines(root: &Path, message: &str, mark: &str) -> String {
    write(root, ".index/message.txt", message);
    let out = neutral(
        Command::new(env!("CARGO_BIN_EXE_repo"))
            .args(["check", "--message", ".index/message.txt"])
            .current_dir(root),
    )
    .output()
    .expect("run");
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| l.contains(mark))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn the_move_commit_passes_s_9_with_its_tree_move_line_and_not_without() {
    let dir = fixture();
    let root = dir.path();
    move_to_dates(root, &[]);
    git(root, &["reset", "-q", "--soft", "HEAD~1"]);
    let with = hook_check(root, "D-100 move\n\nTree-Move: D-100\n");
    assert_eq!(with, "", "{with}");
    let without = hook_check(root, "D-100 move\n");
    assert!(without.contains("a task went or moved"), "{without}");
}

#[test]
fn a_failing_commit_rolls_back_and_the_command_fails() {
    let dir = fixture();
    let root = dir.path();
    write(root, ".git/hooks/pre-commit", "#!/bin/sh\nexit 1\n");
    Command::new("chmod")
        .args(["+x", ".git/hooks/pre-commit"])
        .current_dir(root)
        .status()
        .expect("chmod");
    let out = move_to_dates(root, &[]);
    assert!(!out.status.success(), "{}", said(&out));
    assert!(said(&out).contains("rolled back"), "{}", said(&out));
    assert!(git(root, &["status", "--porcelain"]).is_empty());
    assert!(
        root.join("records/tasks/d/0-999/0-99/d-2-the-goal.md")
            .exists()
    );
}
