use crate::support::{Repo, git_in, repo};
use std::path::{Path, PathBuf};

fn started(r: &Repo) -> PathBuf {
    r.repo(&r.root, &["start", "D-1"]).expect("start");
    let tree = r.dir.path().join("repo.worktrees/d-1");
    r.commit_in(&tree, "src/app.ts", "export const app = 2;\n");
    tree
}

fn first_line(tree: &Path) -> String {
    let head = git_in(tree, &["rev-parse", "HEAD"]);
    let note = git_in(tree, &["notes", "--ref", "review", "show", &head]);
    note.lines().next().unwrap_or("").to_owned()
}

#[test]
fn review_writes_the_verdict_line_from_the_findings_and_counts_rounds() {
    let r = repo();
    let tree = started(&r);
    let none = r.repo(&r.root, &["review", "D-1", "changes", "rename it"]);
    assert!(none.expect_err("no finding").contains("MUST FIX"));
    let notes = "Read it.\n\nMUST FIX\n1. rename it\n\nSHOULD FIX\n- a test\n- a doc\n";
    r.repo(&r.root, &["review", "D-1", "changes", notes])
        .expect("changes");
    assert_eq!(
        first_line(&tree),
        "changes task=D-1 round=1 must=1 should=2"
    );
    let blocked = r.repo(&r.root, &["review", "D-1", "approve", "MUST FIX\n- x"]);
    assert!(blocked.expect_err("must").contains("blocks approval"));
    r.commit_in(&tree, "src/app.ts", "export const app = 3;\n");
    let said = r
        .repo(
            &r.root,
            &["review", "D-1", "approve", "SHOULD FIX\n- later"],
        )
        .expect("approve");
    assert!(
        said.contains("approve task=D-1 round=2 must=0 should=1"),
        "{said}"
    );
    r.commit_in(&tree, "src/app.ts", "export const app = 4;\n");
    let third = r.repo(&r.root, &["review", "D-1", "changes", "MUST FIX\n1. x"]);
    assert!(third.expect_err("rounds").contains("reviewRounds 2"));
    r.repo(&r.root, &["review", "D-1", "approve", "ok"])
        .expect("approve past the limit");
    assert_eq!(
        first_line(&tree),
        "approve task=D-1 round=3 must=0 should=0"
    );
    r.repo(&r.root, &["land", "D-1", "done"]).expect("land");
}

#[test]
fn land_writes_check_warnings_and_carries_the_builders_lines() {
    let r = repo();
    let tree = started(&r);
    let message = "work\n\nEvidence: D-1\nOwner-Approved: msg-20261219-4\n";
    crate::support::write(&tree, "src/more.ts", "export const more = 1;\n");
    git_in(&tree, &["add", "-A"]);
    git_in(&tree, &["commit", "-q", "-m", message]);
    r.approve("D-1");
    r.repo(&r.root, &["land", "D-1", "done"]).expect("land");
    let body = git_in(&r.root, &["log", "-1", "--format=%B", "main"]);
    let lines: Vec<&str> = body.lines().skip(2).collect();
    assert_eq!(lines[0], "Task: D-1");
    assert!(lines[1].starts_with("Check-Warnings: "), "{body}");
    assert_eq!(
        lines[2..],
        ["Evidence: D-1", "Owner-Approved: msg-20261219-4"]
    );
}
