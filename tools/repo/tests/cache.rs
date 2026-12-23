use std::fs;
use std::path::Path;
use std::process::Command;

const JUSTFILE: &str = "[positional-arguments]\ncheck-run part=\"all\" message=\"\":\n    @echo run >> calls; exit \"$(cat verdict)\"\n";

fn git(root: &Path, args: &[&str]) {
    let ok = Command::new("git")
        .args(args)
        .current_dir(root)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@t")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@t")
        .status()
        .expect("git")
        .success();
    assert!(ok, "git {args:?}");
}

fn setup() -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("tempdir");
    let root = dir.path();
    git(root, &["init", "-q", "-b", "main"]);
    fs::write(root.join("justfile"), JUSTFILE).expect("justfile");
    fs::write(root.join(".gitignore"), "calls\n.index/\n").expect("ignore");
    fs::write(root.join("verdict"), "0\n").expect("verdict");
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "one"]);
    dir
}

fn run(root: &Path, index: &str) -> bool {
    Command::new(env!("CARGO_BIN_EXE_repo"))
        .args(["cached", "all", "msg"])
        .current_dir(root)
        .env("REPO_BASE", "")
        .env("REPO_COMMIT_INDEX", index)
        .env_remove("GITHUB_HEAD_REF")
        .output()
        .expect("repo")
        .status
        .success()
}

fn check(root: &Path, base: &str) -> bool {
    Command::new(env!("CARGO_BIN_EXE_repo"))
        .args(["cached", "all", ""])
        .current_dir(root)
        .env("REPO_BASE", base)
        .env_remove("GITHUB_HEAD_REF")
        .env_remove("REPO_COMMIT_INDEX")
        .output()
        .expect("repo")
        .status
        .success()
}

fn runs(root: &Path) -> usize {
    fs::read_to_string(root.join("calls")).map_or(0, |s| s.lines().count())
}

fn step(root: &Path, base: &str, want: usize, why: &str) {
    assert!(check(root, base), "{why}");
    assert_eq!(runs(root), want, "{why}");
}

#[test]
fn a_green_tree_is_checked_once_and_any_change_checks_it_again() {
    let dir = setup();
    let root = dir.path();
    step(root, "", 1, "a first run");
    step(root, "", 1, "a second run on the same tree is a hit");
    fs::write(root.join("a.md"), "new\n").expect("file");
    step(root, "", 2, "an untracked file misses");
    fs::write(root.join("justfile"), format!("{JUSTFILE}\n")).expect("justfile");
    step(root, "", 3, "a changed file misses");
    step(root, "abc", 4, "another REPO_BASE misses");
    git(root, &["switch", "-q", "-c", "other"]);
    step(root, "abc", 5, "another branch misses");
    step(root, "abc", 5, "and then hits");
}

#[test]
fn a_failing_tree_is_never_cached() {
    let dir = setup();
    let root = dir.path();
    fs::write(root.join("verdict"), "1\n").expect("verdict");
    assert!(!check(root, ""));
    assert!(!check(root, ""));
    assert_eq!(runs(root), 2, "a failing tree runs every time");
    fs::write(root.join("verdict"), "0\n").expect("verdict");
    assert!(check(root, ""));
    assert!(check(root, ""));
    assert_eq!(runs(root), 3);
}

fn turn(root: &Path, index: &str, want: usize, why: &str) {
    assert!(run(root, index), "{why}");
    assert_eq!(runs(root), want, "{why}");
}

#[test]
fn the_commit_message_and_the_commit_index_are_in_the_key() {
    let dir = setup();
    let root = dir.path();
    fs::write(root.join(".gitignore"), "calls\n.index/\nmsg\nidx\n").expect("ignore");
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "two"]);
    fs::write(root.join("msg"), "first message\n").expect("msg");
    turn(root, "", 1, "a first run");
    turn(root, "", 1, "the same message hits");
    fs::write(root.join("msg"), "second message\n").expect("msg");
    turn(root, "", 2, "another message misses");
    turn(root, "", 2, "and then hits");
    let index = root.join("idx");
    let ok = Command::new("git")
        .args(["read-tree", "HEAD~1"])
        .current_dir(root)
        .env("GIT_INDEX_FILE", &index)
        .status()
        .expect("git")
        .success();
    assert!(ok, "the commit index stages the first commit");
    let index = index.to_str().expect("path");
    turn(
        root,
        index,
        3,
        "another commit index, same working tree, misses",
    );
    turn(root, index, 3, "and then hits");
    turn(
        root,
        "",
        3,
        "back to the default index hits the earlier result",
    );
}

#[test]
fn a_hidden_file_flag_turns_the_cache_off() {
    for flag in ["--skip-worktree", "--assume-unchanged"] {
        let dir = setup();
        let root = dir.path();
        step(root, "", 1, "a first run");
        git(root, &["update-index", flag, "verdict"]);
        step(root, "", 2, flag);
        step(root, "", 3, flag);
        git(
            root,
            &["update-index", &flag.replace("--", "--no-"), "verdict"],
        );
        step(root, "", 3, "the flag cleared, the first result hits");
    }
}
