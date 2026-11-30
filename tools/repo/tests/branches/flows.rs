use crate::support::{git_in, repo, write};
use std::fs;

const BRANCH: &str = "feature/d-1-add-the-button";

fn worktree(r: &crate::support::Repo) -> std::path::PathBuf {
    r.dir.path().join("repo.worktrees/d-1")
}

#[test]
fn start_claims_the_task_on_main_then_opens_its_branch_in_its_own_worktree() {
    let r = repo();
    let out = r.repo(&r.root, &["start", "D-1"]).expect("start");
    assert!(out.contains(BRANCH), "{out}");
    assert!(worktree(&r).join("src/app.ts").exists());
    assert_eq!(r.state("d-1-add-the-button.md"), "claimed");
    assert_eq!(r.subjects("main")[0], "records: D-1 claimed");
    assert_eq!(git_in(&r.root, &["status", "--porcelain"]), "");
    let again = r.repo(&r.root, &["start", "D-1"]).expect_err("claimed");
    assert!(again.contains("D-1 is claimed"), "{again}");
    let kind = r
        .repo(&r.root, &["start", "D-2", "spike"])
        .expect_err("type");
    assert!(kind.contains("no branch type spike"), "{kind}");
}

#[test]
fn start_refuses_outside_a_clean_main_checkout() {
    let r = repo();
    write(&r.root, "src/app.ts", "export const app = 2;\n");
    let dirty = r.repo(&r.root, &["start", "D-1"]).expect_err("dirty");
    assert!(dirty.contains("uncommitted"), "{dirty}");
    git_in(&r.root, &["checkout", "-q", "src/app.ts"]);
    r.repo(&r.root, &["start", "D-1"]).expect("start");
    let inside = r
        .repo(&worktree(&r), &["start", "D-2"])
        .expect_err("branch");
    assert!(inside.contains("main checkout"), "{inside}");
}

#[test]
fn land_squashes_the_branch_onto_main_closes_the_task_and_removes_the_branch() {
    let r = repo();
    r.repo(&r.root, &["start", "D-1"]).expect("start");
    let tree = worktree(&r);
    r.commit_in(&tree, "src/app.ts", "export const app = 2;\n");
    r.commit_in(&tree, "src/app.ts", "export const app = 3;\n");
    r.approve("D-1");
    let out = r
        .repo(&tree, &["land", "D-1", "the button is there"])
        .expect("land");
    assert!(out.contains("landed on main"), "{out}");
    assert_eq!(
        r.subjects("main")[..2],
        ["records: D-1 done", "D-1 Add the button"]
    );
    assert_eq!(
        fs::read_to_string(r.root.join("src/app.ts")).expect("read"),
        "export const app = 3;\n"
    );
    assert_eq!(r.state("d-1-add-the-button.md"), "done");
    assert_eq!(git_in(&r.root, &["branch", "--list", BRANCH]), "");
    assert!(!tree.exists());
}

#[test]
fn land_stops_on_a_red_check_and_leaves_main_as_it_was() {
    let r = repo();
    r.repo(&r.root, &["start", "D-1"]).expect("start");
    let tree = worktree(&r);
    r.commit_in(&tree, "src/app.ts", "export const app = 2;\n");
    let before = git_in(&r.root, &["rev-parse", "main"]);
    r.approve("D-1");
    let red = r
        .with_check(&r.root, &["land", "D-1", "x"], "1")
        .expect_err("red");
    assert!(red.contains("just check fails"), "{red}");
    assert_eq!(git_in(&r.root, &["rev-parse", "main"]), before);
    assert!(tree.exists());
}

#[test]
fn land_writes_the_record_lists_into_the_squash_commit() {
    let r = repo();
    r.repo(&r.root, &["start", "D-1"]).expect("start");
    let tree = worktree(&r);
    r.commit_in(
        &tree,
        "docs/adr/0002-two.md",
        "---\nid: \"ADR-0002\"\nstatus: \"proposed\"\nsummary: \"Two\"\n---\n# ADR-0002 — Two\n",
    );
    r.approve("D-1");
    r.repo(&r.root, &["land", "D-1", "an ADR"]).expect("land");
    let squash = r.subjects("main")[1].clone();
    assert_eq!(squash, "D-1 Add the button");
    let status = git_in(&r.root, &["show", "HEAD~1:docs/status.md"]);
    assert!(status.contains("0002-two.md"), "{status}");
}

fn commit_old(tree: &std::path::Path) {
    write(tree, "src/app.ts", "export const app = 2;\n");
    git_in(tree, &["add", "-A"]);
    let old = "2020-01-01T00:00:00";
    let date = [("GIT_COMMITTER_DATE", old), ("GIT_AUTHOR_DATE", old)];
    let out = std::process::Command::new("git")
        .args(["commit", "-q", "-m", "old"])
        .envs(date)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@t")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@t")
        .current_dir(tree)
        .status()
        .expect("commit");
    assert!(out.success());
}

#[test]
fn branches_flags_a_name_outside_the_convention_an_old_branch_and_one_whose_task_is_done() {
    let r = repo();
    r.repo(&r.root, &["start", "D-1"]).expect("start");
    let tree = worktree(&r);
    commit_old(&tree);
    git_in(&r.root, &["branch", "wip"]);
    git_in(&r.root, &["branch", "fix/d-2-fix-the-crash"]);
    let file = "records/tasks/d-2-fix-the-crash.md";
    let text = std::fs::read_to_string(r.root.join(file)).expect("read");
    write(
        &r.root,
        file,
        &text.replace("state: \"open\"", "state: \"done\""),
    );
    git_in(&r.root, &["commit", "-q", "-am", "done"]);
    let rows = r.repo(&r.root, &["branches"]).expect("branches");
    let line = |name: &str| {
        rows.lines()
            .find(|l| l.starts_with(name))
            .unwrap_or("")
            .to_owned()
    };
    assert!(!line("main").contains('!'), "{rows}");
    assert!(
        line("wip").contains("not in the branch convention"),
        "{rows}"
    );
    assert!(line(BRANCH).contains("older than 1 day"), "{rows}");
    assert!(
        line("fix/d-2").contains("its task is done: delete the branch"),
        "{rows}"
    );
}

#[test]
fn land_writes_the_lists_with_the_landed_trees_own_generator() {
    let r = repo();
    r.repo(&r.root, &["start", "D-1"]).expect("start");
    let tree = worktree(&r);
    write(
        &tree,
        "own-lists.sh",
        "#!/bin/sh\n\"$REPO_BIN\" lists\nprintf 'new format\\n' >> records/tasks/README.md\n",
    );
    fs::set_permissions(
        tree.join("own-lists.sh"),
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .expect("chmod");
    git_in(&tree, &["add", "-A"]);
    git_in(&tree, &["commit", "-q", "-m", "work"]);
    r.approve("D-1");
    r.repo(&tree, &["land", "D-1", "done"]).expect("land");
    let squash = git_in(&r.root, &["show", "main~1:records/tasks/README.md"]);
    assert!(squash.contains("new format"), "{squash}");
    assert_eq!(git_in(&r.root, &["status", "--porcelain"]), "");
}

#[test]
fn land_refuses_without_an_approval_of_this_head_and_says_how_to_get_one() {
    let r = repo();
    r.repo(&r.root, &["start", "D-1"]).expect("start");
    let tree = worktree(&r);
    r.commit_in(&tree, "src/app.ts", "export const app = 2;\n");
    let none = r.repo(&r.root, &["land", "D-1", "x"]).expect_err("none");
    assert!(none.contains("just review D-1 approve"), "{none}");
    r.repo(&r.root, &["review", "D-1", "changes", "rename it"])
        .expect("changes");
    let asked = r.repo(&r.root, &["land", "D-1", "x"]).expect_err("changes");
    assert!(asked.contains("asks for changes"), "{asked}");
    r.approve("D-1");
    let head = git_in(&tree, &["rev-parse", "HEAD"]);
    let note = git_in(&tree, &["notes", "--ref", "review", "show", &head]);
    assert_eq!(note, "approve\nreads well");
    r.commit_in(&tree, "src/app.ts", "export const app = 3;\n");
    let stale = r.repo(&r.root, &["land", "D-1", "x"]).expect_err("stale");
    assert!(stale.contains("has no approval"), "{stale}");
    let bad = r
        .repo(&r.root, &["review", "D-1", "maybe", ""])
        .expect_err("verdict");
    assert!(bad.contains("approve or changes"), "{bad}");
    assert_eq!(r.state("d-1-add-the-button.md"), "claimed");
}

#[test]
fn land_warns_when_the_squash_passes_max_diff_lines() {
    let r = repo();
    r.repo(&r.root, &["start", "D-1"]).expect("start");
    let tree = worktree(&r);
    let big = "x\n".repeat(401);
    r.commit_in(&tree, "src/big.ts", &big);
    r.approve("D-1");
    let out = crate::support::run(&tree, &r.bin(), &["land", "D-1", "x"], &[]);
    assert!(out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("over maxDiffLines (400)"), "{err}");
}
