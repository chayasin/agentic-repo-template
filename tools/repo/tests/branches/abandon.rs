use crate::support::{git_in, repo, write};
use std::process::Command;

const BRANCH: &str = "feature/d-1-add-the-button";

fn commit_long_ago(tree: &std::path::Path) {
    write(tree, "src/app.ts", "export const app = 2;\n");
    git_in(tree, &["add", "-A"]);
    commit_dated(tree, "2020-01-01T00:00:00");
}

fn commit_dated(tree: &std::path::Path, when: &str) {
    let out = Command::new("git")
        .args(["commit", "-q", "-m", "work"])
        .env("GIT_AUTHOR_DATE", when)
        .env("GIT_COMMITTER_DATE", when)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@t")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@t")
        .current_dir(tree)
        .output()
        .expect("git");
    assert!(out.status.success());
}

#[test]
fn abandon_frees_a_claimed_task_and_keeps_its_branch_and_worktree() {
    let r = repo();
    r.repo(&r.root, &["start", "D-1"]).expect("start");
    let file = r
        .root
        .join("records/tasks/d/0-999/0-99/d-1-add-the-button.md");
    let claimed = std::fs::read_to_string(&file).expect("read");
    assert!(claimed.contains("\nstarted: \"20"), "{claimed}");
    let out = r.repo(&r.root, &["abandon", "D-1"]).expect("abandon");
    assert!(out.contains("D-1 is open again"), "{out}");
    let freed = std::fs::read_to_string(&file).expect("read");
    assert!(!freed.contains("started:"), "{freed}");
    assert_eq!(r.state("d-1-add-the-button.md"), "open");
    assert_eq!(r.subjects("main")[0], "records: D-1 freed");
    assert_eq!(git_in(&r.root, &["status", "--porcelain"]), "");
    assert!(r.dir.path().join("repo.worktrees/d-1").exists());
    assert!(git_in(&r.root, &["branch", "--list", BRANCH]).contains(BRANCH));
}

#[test]
fn abandon_refuses_an_open_task_a_missing_task_and_a_dirty_or_branch_checkout() {
    let r = repo();
    let open = r.repo(&r.root, &["abandon", "D-1"]).expect_err("open");
    assert!(open.contains("D-1 is open"), "{open}");
    let none = r.repo(&r.root, &["abandon", "D-9"]).expect_err("none");
    assert!(none.contains("no task D-9"), "{none}");
    r.repo(&r.root, &["start", "D-1"]).expect("start");
    write(&r.root, "src/app.ts", "export const app = 9;\n");
    let dirty = r.repo(&r.root, &["abandon", "D-1"]).expect_err("dirty");
    assert!(dirty.contains("uncommitted"), "{dirty}");
    assert_eq!(r.state("d-1-add-the-button.md"), "claimed");
}

#[test]
fn branches_flags_a_claim_idle_for_stale_hours_and_not_a_fresh_one() {
    let r = repo();
    let old = "2020-01-01T00:00:00";
    r.with_env(
        &r.root,
        &["start", "D-1"],
        &[("GIT_COMMITTER_DATE", old), ("GIT_AUTHOR_DATE", old)],
    )
    .expect("start");
    let tree = r.dir.path().join("repo.worktrees/d-1");
    commit_long_ago(&tree);
    let list = |r: &crate::support::Repo| r.repo(&r.root, &["branches"]).expect("branches");
    let line = |rows: &str| {
        rows.lines()
            .find(|l| l.starts_with(BRANCH))
            .unwrap_or("")
            .to_owned()
    };
    assert!(line(&list(&r)).contains("no commit for"), "{}", list(&r));
    write(&tree, "fresh.txt", "x\n");
    git_in(&tree, &["add", "-A"]);
    git_in(&tree, &["commit", "-q", "-m", "now"]);
    assert!(!line(&list(&r)).contains("no commit for"), "{}", list(&r));
    r.repo(&r.root, &["abandon", "D-1"]).expect("abandon");
    assert!(!line(&list(&r)).contains("no commit for"), "{}", list(&r));
}

#[test]
fn abandon_refuses_a_done_task() {
    let r = repo();
    r.repo(&r.root, &["start", "D-1"]).expect("start");
    let tree = r.dir.path().join("repo.worktrees/d-1");
    r.commit_in(&tree, "src/app.ts", "export const app = 2;\n");
    r.approve("D-1");
    r.repo(&r.root, &["land", "D-1", "done"]).expect("land");
    let refused = r.repo(&r.root, &["abandon", "D-1"]).expect_err("done");
    assert!(refused.contains("D-1 is done"), "{refused}");
}

#[test]
fn a_new_hotfix_claim_from_an_old_release_is_not_flagged_idle() {
    let r = repo();
    write(&r.root, "src/old.ts", "export const old = 1;\n");
    git_in(&r.root, &["add", "-A"]);
    commit_dated(&r.root, "2020-01-01T00:00:00");
    git_in(&r.root, &["tag", "-a", "v1.0.0", "-m", "v1.0.0"]);
    r.commit_in(&r.root, "src/app.ts", "export const app = 2;\n");
    r.repo(&r.root, &["hotfix", "D-2", "1.0"]).expect("hotfix");
    let rows = r.repo(&r.root, &["branches"]).expect("branches");
    let line = rows
        .lines()
        .find(|l| l.starts_with("hotfix/1.0/d-2"))
        .unwrap_or("");
    assert!(!line.contains("no commit for"), "{rows}");
}
