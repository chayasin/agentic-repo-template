use crate::support::{Repo, git_in, repo, run};
use std::fs;

fn land_logging(r: &Repo, file: &str, text: &str) -> String {
    r.repo(&r.root, &["start", "D-1"]).expect("start");
    let tree = r.dir.path().join("repo.worktrees/d-1");
    r.commit_in(&tree, file, text);
    r.approve("D-1");
    let log = r.dir.path().join("calls");
    r.with_env(
        &tree,
        &["land", "D-1", "x"],
        &[("STUB_LOG", &log.to_string_lossy())],
    )
    .expect("land");
    fs::read_to_string(log).expect("log")
}

fn exit_since(r: &Repo, base: &str) -> i32 {
    run(&r.root, &r.bin(), &["tool-untouched", "--since", base], &[])
        .status
        .code()
        .expect("code")
}

#[test]
fn land_checks_the_change_and_the_tool_decides_what_that_runs() {
    let r = repo();
    let calls = land_logging(&r, "docs/note.md", "a note\n");
    assert_eq!(
        calls.lines().find(|l| l.starts_with("check")),
        Some("check changed main")
    );
}

#[test]
fn a_change_since_a_base_runs_the_rust_checks_only_when_it_touches_the_tool() {
    let r = repo();
    git_in(&r.root, &["checkout", "-q", "-b", "other"]);
    assert_eq!(exit_since(&r, "main"), 1);
    r.commit_in(&r.root, "docs/a.md", "a\n");
    r.commit_in(&r.root, "src/app.ts", "export const app = 2;\n");
    assert_eq!(exit_since(&r, "main"), 0);
    r.commit_in(&r.root, ".cargo/config.toml", "x\n");
    assert_eq!(exit_since(&r, "main"), 1);
    git_in(&r.root, &["checkout", "-q", "main"]);
    git_in(&r.root, &["checkout", "-q", "-b", "third"]);
    r.commit_in(&r.root, "tools/repo/src/x.rs", "x\n");
    assert_eq!(exit_since(&r, "main"), 1);
    assert_eq!(exit_since(&r, "nowhere"), 1);
}

#[test]
fn a_release_runs_the_whole_check() {
    let r = repo();
    let log = r.dir.path().join("calls");
    r.with_env(
        &r.root,
        &["release", "1.0.0-rc.1"],
        &[("STUB_LOG", &log.to_string_lossy())],
    )
    .expect("release");
    assert_eq!(fs::read_to_string(log).expect("log"), "check\n");
}
