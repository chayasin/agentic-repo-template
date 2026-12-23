use crate::support::{all_lines, commit, committed, git, new_settings, write};
use std::path::Path;

const OVER: &str = "apps/a/src/over.rs";
const SHORT: &str = "apps/a/src/short.rs";
const IDLE: &str = "apps/a/src/idle.rs";
const SMALL: &str = "apps/a/src/small.rs";
const SPEC: &str = "apps/a/tests/spec.rs";

fn body(lines: usize) -> String {
    "let a = 1;\n".repeat(lines)
}

fn tree() -> tempfile::TempDir {
    let files = [
        (OVER, body(250)),
        (SHORT, body(250)),
        (IDLE, body(250)),
        (SMALL, body(190)),
        (SPEC, body(450)),
    ];
    let files: Vec<(&str, &str)> = files.iter().map(|(p, t)| (*p, t.as_str())).collect();
    committed(&new_settings(), &files)
}

fn s17(root: &Path) -> Vec<String> {
    let mut lines: Vec<String> = all_lines(root)
        .into_iter()
        .filter(|l| l.contains("  S-17"))
        .collect();
    lines.sort();
    lines
}

fn fails(lines: &[String]) -> Vec<&str> {
    lines
        .iter()
        .filter(|l| l.contains("  S-17  "))
        .map(|l| l.split("  S-17").next().unwrap_or(""))
        .collect()
}

fn warns(lines: &[String]) -> Vec<&str> {
    lines
        .iter()
        .filter(|l| l.contains("  S-17 warn  "))
        .map(|l| l.split("  S-17").next().unwrap_or(""))
        .collect()
}

#[test]
fn on_main_with_no_change_every_long_file_warns_and_none_fails() {
    let dir = tree();
    let lines = s17(dir.path());
    assert!(fails(&lines).is_empty(), "{lines:?}");
    assert_eq!(warns(&lines), [IDLE, OVER, SHORT, SPEC], "{lines:?}");
    assert!(
        lines.contains(&format!(
            "{OVER}  S-17 warn  250 lines, over the limit of 200"
        )),
        "{lines:?}"
    );
}

#[test]
fn on_a_branch_a_touched_file_that_grew_fails_and_the_rest_warn() {
    let dir = tree();
    let root = dir.path();
    git(root, &["checkout", "-qb", "feature/d-1-one"]);
    write(root, OVER, &body(260));
    write(root, SHORT, &body(240));
    write(root, SMALL, &body(199));
    write(root, "apps/a/src/fresh.rs", &body(210));
    write(root, SPEC, &body(460));
    commit(root, "code");
    let lines = s17(root);
    assert_eq!(
        fails(&lines),
        ["apps/a/src/fresh.rs", OVER, SPEC],
        "{lines:?}"
    );
    assert_eq!(warns(&lines), [IDLE, SHORT], "{lines:?}");
}

#[test]
fn a_touched_file_that_shrank_or_stays_under_the_limit_does_not_fail() {
    let dir = tree();
    let root = dir.path();
    git(root, &["checkout", "-qb", "feature/d-1-one"]);
    write(root, SHORT, &body(240));
    write(root, SMALL, &body(200));
    write(root, SPEC, &body(449));
    commit(root, "code");
    let lines = s17(root);
    assert!(fails(&lines).is_empty(), "{lines:?}");
    assert_eq!(warns(&lines), [IDLE, OVER, SHORT, SPEC], "{lines:?}");
}

#[test]
fn a_file_longer_than_the_fork_point_fails_even_when_a_later_commit_trims_it() {
    let dir = tree();
    let root = dir.path();
    git(root, &["checkout", "-qb", "feature/d-1-one"]);
    write(root, OVER, &body(300));
    commit(root, "grow");
    write(root, OVER, &body(251));
    commit(root, "trim");
    let lines = s17(root);
    assert_eq!(fails(&lines), [OVER], "{lines:?}");
    write(root, OVER, &body(250));
    commit(root, "trim again");
    let lines = s17(root);
    assert!(fails(&lines).is_empty(), "{lines:?}");
}

#[test]
fn on_main_a_staged_change_fails_only_what_it_grows() {
    let dir = tree();
    let root = dir.path();
    write(root, OVER, &body(251));
    write(root, SHORT, &body(100));
    git(root, &["add", "-A"]);
    let lines = s17(root);
    assert_eq!(fails(&lines), [OVER], "{lines:?}");
    assert_eq!(warns(&lines), [IDLE, SPEC], "{lines:?}");
}

#[test]
fn a_new_file_not_yet_added_fails_when_over_the_limit() {
    let dir = tree();
    let root = dir.path();
    write(root, "apps/a/src/fresh.rs", &body(201));
    let lines = s17(root);
    assert_eq!(fails(&lines), ["apps/a/src/fresh.rs"], "{lines:?}");
}

fn check_with_base(root: &Path, base: &str) -> Vec<String> {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_repo"))
        .arg("check")
        .env("REPO_BASE", base)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env_remove("REPO_COMMIT_INDEX")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .current_dir(root)
        .output()
        .expect("run");
    let mut lines: Vec<String> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| l.contains("  S-17"))
        .map(str::to_owned)
        .collect();
    lines.sort();
    lines
}

fn head(root: &Path) -> String {
    let out = std::process::Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(root)
        .output()
        .expect("git");
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

#[test]
fn a_push_to_main_compares_with_repo_base() {
    let dir = tree();
    let root = dir.path();
    let before = head(root);
    write(root, OVER, &body(260));
    write(root, SHORT, &body(240));
    commit(root, "push");
    let lines = check_with_base(root, &before);
    assert_eq!(fails(&lines), [OVER], "{lines:?}");
    assert_eq!(warns(&lines), [IDLE, SHORT, SPEC], "{lines:?}");
    let none = s17(root);
    assert!(fails(&none).is_empty(), "{none:?}");
}

#[test]
fn on_a_branch_repo_base_does_not_loosen_the_fork_point() {
    let dir = tree();
    let root = dir.path();
    git(root, &["checkout", "-qb", "feature/d-1-one"]);
    write(root, OVER, &body(300));
    commit(root, "grow");
    let middle = head(root);
    write(root, OVER, &body(251));
    commit(root, "trim");
    let lines = check_with_base(root, &middle);
    assert_eq!(fails(&lines), [OVER], "{lines:?}");
}

#[test]
fn a_moved_over_length_file_counts_as_new_and_fails() {
    let dir = tree();
    let root = dir.path();
    git(root, &["checkout", "-qb", "feature/d-1-one"]);
    git(root, &["mv", IDLE, "apps/a/src/moved.rs"]);
    commit(root, "move");
    let lines = s17(root);
    assert_eq!(fails(&lines), ["apps/a/src/moved.rs"], "{lines:?}");
}
