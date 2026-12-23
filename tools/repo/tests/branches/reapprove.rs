use crate::support::{Repo, git_in, repo};
use std::path::{Path, PathBuf};
use std::process::Command;

const MANY: &str = "a\nb\nc\nd\ne\nf\ng\n";

fn started(r: &Repo, base: &str, branch: &str, main: &str) -> PathBuf {
    r.commit_in(&r.root, "src/many.ts", base);
    r.repo(&r.root, &["start", "D-1"]).expect("start");
    let tree = r.dir.path().join("repo.worktrees/d-1");
    r.commit_in(&tree, "src/many.ts", branch);
    r.approve("D-1");
    r.commit_in(&r.root, "src/many.ts", main);
    tree
}

fn rebase_resolving(tree: &Path, resolved: &str) {
    let git = |args: &[&str]| {
        Command::new("git")
            .args(args)
            .current_dir(tree)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_AUTHOR_NAME", "t")
            .env("GIT_AUTHOR_EMAIL", "t@t")
            .env("GIT_COMMITTER_NAME", "t")
            .env("GIT_COMMITTER_EMAIL", "t@t")
            .output()
            .expect("git")
    };
    assert!(!git(&["rebase", "main"]).status.success(), "no conflict");
    crate::support::write(tree, "src/many.ts", resolved);
    git(&["add", "src/many.ts"]);
    assert!(
        git(&["-c", "core.editor=true", "rebase", "--continue"])
            .status
            .success()
    );
}

fn note(r: &Repo, tree: &Path) -> String {
    let head = git_in(tree, &["rev-parse", "HEAD"]);
    git_in(&r.root, &["notes", "--ref", "review", "show", &head])
}

fn reapproved(
    resolved: &str,
    base: &str,
    branch: &str,
    main: &str,
) -> (Repo, Result<String, String>) {
    let r = repo();
    let tree = started(&r, base, branch, main);
    rebase_resolving(&tree, resolved);
    let said = r.repo(&r.root, &["reapprove", "D-1", "resolved"]);
    (r, said)
}

const KEYS: &str = "k:\n  a: 1\n  b: 2\n  c: 3\n  d: 4\n";
const SEVEN: &str = "k:\n  a: 1\n  b: 2\n  c: 3\n  d: 4\n  e: 5\n  f: 6\n  g: 7\n";
const FNS: &str = "fn f() {\n    a1\n    a2\n}\nfn g() {\n    c1\n    c2\n}\n";

#[test]
fn a_rebase_with_a_trivial_conflict_drops_the_approval_and_reapprove_carries_it() {
    let r = repo();
    let tree = started(
        &r,
        MANY,
        &MANY.replacen('a', "A", 1),
        &MANY.replacen('b', "B", 1),
    );
    rebase_resolving(&tree, "A\nB\nc\nd\ne\nf\ng\n");
    let err = r.repo(&r.root, &["land", "D-1", "x"]).expect_err("dropped");
    assert!(err.contains("has no approval"), "{err}");
    let said = r
        .repo(
            &r.root,
            &["reapprove", "D-1", "kept both lines in src/many.ts"],
        )
        .expect("reapprove");
    assert!(said.contains("approve, carried from"), "{said}");
    let carried = note(&r, &tree);
    let first = "approve task=D-1 round=1 must=0 should=0 carried-from=";
    assert!(carried.starts_with(first), "{carried}");
    assert!(carried.contains("\nreads well\n"), "{carried}");
    assert!(
        carried.contains("reapproved at") && carried.contains("kept both lines in src/many.ts"),
        "{carried}"
    );
    r.repo(&r.root, &["land", "D-1", "x"]).expect("land");
    assert_eq!(r.state("d-1-add-the-button.md"), "done");
}

#[test]
fn reapprove_refuses_when_the_resolution_changed_the_branchs_own_lines() {
    let (r, said) = reapproved(
        "AA\nB\nc\nd\ne\nf\ng\n",
        MANY,
        &MANY.replacen('a', "A", 1),
        &MANY.replacen('b', "B", 1),
    );
    assert!(
        said.expect_err("changed")
            .contains("just review D-1 approve")
    );
    let err = r
        .repo(&r.root, &["land", "D-1", "x"])
        .expect_err("unreviewed");
    assert!(err.contains("has no approval"), "{err}");
}

#[test]
fn reapprove_refuses_a_resolution_that_only_re_indented_the_branchs_line() {
    let (_, said) = reapproved(
        "k:\n    a: 9\n  b: 5\n  c: 3\n  d: 4\n",
        KEYS,
        &KEYS.replace("a: 1", "a: 9"),
        &KEYS.replace("b: 2", "b: 5"),
    );
    assert!(said.is_err(), "{said:?}");
}

#[test]
fn reapprove_refuses_a_line_that_moved_from_one_function_to_another() {
    let branch = FNS.replace("    a1\n", "    a1\n    NEW\n");
    let main = FNS.replace("a2", "A2");
    let moved = "fn f() {\n    a1\n    A2\n}\nfn g() {\n    c1\n    NEW\n    c2\n}\n";
    let (_, said) = reapproved(moved, FNS, &branch, &main);
    assert!(said.expect_err("moved").contains("just review D-1 approve"));
}

#[test]
fn reapprove_accepts_a_line_that_stayed_in_its_function() {
    let branch = FNS.replace("    a1\n", "    a1\n    NEW\n");
    let main = FNS.replace("a2", "A2");
    let kept = "fn f() {\n    a1\n    NEW\n    A2\n}\nfn g() {\n    c1\n    c2\n}\n";
    let (_, said) = reapproved(kept, FNS, &branch, &main);
    assert!(said.is_ok(), "{said:?}");
}

#[test]
fn reapprove_does_not_borrow_the_approval_of_another_tasks_commit() {
    let r = repo();
    r.repo(&r.root, &["start", "D-1"]).expect("start");
    r.repo(&r.root, &["start", "D-2"]).expect("start");
    let one = r.dir.path().join("repo.worktrees/d-1");
    let two = r.dir.path().join("repo.worktrees/d-2");
    r.commit_in(&one, "src/app.ts", "export const app = 2;\n");
    crate::support::write(&two, "src/app.ts", "export const app = 2;\n");
    git_in(&two, &["add", "-A"]);
    git_in(&two, &["commit", "-q", "-m", "other"]);
    r.approve("D-2");
    let err = r
        .repo(&r.root, &["reapprove", "D-1", "same"])
        .expect_err("borrowed");
    assert!(err.contains("no approved commit"), "{err}");
}

#[test]
fn reapprove_needs_a_reason_and_a_head_that_is_not_approved_already() {
    let r = repo();
    started(
        &r,
        MANY,
        &MANY.replacen('a', "A", 1),
        &MANY.replacen('b', "B", 1),
    );
    let err = r
        .repo(&r.root, &["reapprove", "D-1", " "])
        .expect_err("why");
    assert!(err.contains("usage: reapprove"), "{err}");
    let err = r
        .repo(&r.root, &["reapprove", "D-1", "why"])
        .expect_err("again");
    assert!(err.contains("approved already"), "{err}");
}

#[test]
fn reapprove_refuses_a_branch_that_was_never_approved() {
    let r = repo();
    r.repo(&r.root, &["start", "D-1"]).expect("start");
    let tree = r.dir.path().join("repo.worktrees/d-1");
    r.commit_in(&tree, "src/app.ts", "export const app = 2;\n");
    let err = r
        .repo(&r.root, &["reapprove", "D-1", "why"])
        .expect_err("none");
    assert!(err.contains("no approved commit"), "{err}");
}

fn main_changes(text: &str) -> String {
    ["a: 1", "b: 2", "f: 6", "g: 7"]
        .iter()
        .fold(text.to_owned(), |t, k| t.replace(k, &format!("{k}0")))
}

#[test]
fn reapprove_refuses_a_line_moved_next_to_another_line_main_changed() {
    let branch = SEVEN.replace("  a: 1\n", "  a: 1\n  x: 0\n");
    let moved = "k:\n  a: 10\n  b: 20\n  c: 3\n  d: 4\n  e: 5\n  f: 60\n  x: 0\n  g: 70\n";
    let (_, said) = reapproved(moved, SEVEN, &branch, &main_changes(SEVEN));
    assert!(said.expect_err("moved").contains("just review D-1 approve"));
}

#[test]
fn reapprove_accepts_a_line_that_stayed_beside_the_neighbour_main_changed() {
    let branch = SEVEN.replace("  a: 1\n", "  a: 1\n  x: 0\n");
    let kept = "k:\n  a: 10\n  x: 0\n  b: 20\n  c: 3\n  d: 4\n  e: 5\n  f: 60\n  g: 70\n";
    let (_, said) = reapproved(kept, SEVEN, &branch, &main_changes(SEVEN));
    assert!(said.is_ok(), "{said:?}");
}

const LOG: &str =
    "# Log\n\n*Status: accepted, 2026-12-18.*\n*2026-12-18, feat-1: first.*\n\nBody.\n";

fn dated(id: &str) -> String {
    LOG.replace(
        "first.*\n",
        &format!("first.*\n*2026-12-19, {id}: a line.*\n"),
    )
}

#[test]
fn reapprove_accepts_a_rebase_that_merged_main_s_dated_line_beside_its_own() {
    let both = dated("feat-3").replace("line.*\n", "line.*\n*2026-12-19, feat-2: a line.*\n");
    let (_, said) = reapproved(&both, LOG, &dated("feat-2"), &dated("feat-3"));
    assert!(said.is_ok(), "{said:?}");
    let other = dated("feat-2").replace("line.*\n", "line.*\n*2026-12-19, feat-3: a line.*\n");
    let (_, said) = reapproved(&other, LOG, &dated("feat-2"), &dated("feat-3"));
    assert!(said.is_ok(), "{said:?}");
}

#[test]
fn reapprove_refuses_a_rebase_that_merged_main_s_dated_line_and_a_hand_edit() {
    let both = dated("feat-3").replace("line.*\n", "line.*\n*2026-12-19, feat-2: a line.*\n");
    let (_, said) = reapproved(
        &both.replace("Body.", "Body, edited."),
        LOG,
        &dated("feat-2"),
        &dated("feat-3"),
    );
    assert!(
        said.expect_err("edited")
            .contains("just review D-1 approve")
    );
    let (_, said) = reapproved(
        &both.replace("feat-2: a line", "feat-2: a longer line"),
        LOG,
        &dated("feat-2"),
        &dated("feat-3"),
    );
    assert!(
        said.expect_err("edited")
            .contains("just review D-1 approve")
    );
}
