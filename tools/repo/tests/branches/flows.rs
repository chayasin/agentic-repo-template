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
    assert!(again.contains("exists already"), "{again}");
    let kind = r
        .repo(&r.root, &["start", "D-2", "spike"])
        .expect_err("type");
    assert!(kind.contains("the task ID only"), "{kind}");
}

#[test]
fn start_takes_the_branch_type_from_the_tasks_kind_file_and_a_kind_with_none_branches_by_its_name()
{
    let r = repo();
    let task = |id: &str, kind: &str| {
        format!(
            "---\nid: \"{id}\"\nkind: \"{kind}\"\nmilestone: \"M1\"\nstate: \"open\"\ntitle: \"T\"\nresult: \"\"\nfrom: []\nblocked_by: []\n---\n# {id} — T\n\nx\n"
        )
    };
    write(
        &r.root,
        "records/tasks/2026/12/fix-3-mend.md",
        &task("fix-3", "fix"),
    );
    write(
        &r.root,
        "records/tasks/2026/12/feat-4-add.md",
        &task("feat-4", "feat"),
    );
    write(
        &r.root,
        "docs/workflow/kinds/fix.md",
        "---\nname: fix\ndescription: Mends.\nsteps:\n  - { role: builder, gate: just check }\n---\n# fix\n",
    );
    git_in(&r.root, &["add", "-A"]);
    git_in(&r.root, &["commit", "-q", "-m", "two kinds"]);
    let fix = r.repo(&r.root, &["start", "fix-3"]).expect("fix");
    assert!(fix.contains("fix/fix-3-mend from main"), "{fix}");
    let feat = r.repo(&r.root, &["start", "feat-4"]).expect("feat");
    assert!(feat.contains("feature/feat-4-add from main"), "{feat}");
    let listed = r.repo(&r.root, &["branches"]).expect("branches");
    assert!(!listed.contains("not in the branch convention"), "{listed}");
}

fn refuse_commits(r: &crate::support::Repo) {
    let hook = r.root.join(".git/hooks/pre-commit");
    fs::write(&hook, "#!/bin/sh\nexit 1\n").expect("hook");
    fs::set_permissions(&hook, std::os::unix::fs::PermissionsExt::from_mode(0o755)).expect("chmod");
}

#[test]
fn a_start_whose_claim_cannot_be_committed_leaves_the_task_open_and_main_clean() {
    let r = repo();
    let before = git_in(&r.root, &["rev-parse", "main"]);
    refuse_commits(&r);
    let failed = r.repo(&r.root, &["start", "D-1"]).expect_err("hook");
    assert!(failed.contains("commit"), "{failed}");
    assert_eq!(r.state("d-1-add-the-button.md"), "open");
    assert_eq!(git_in(&r.root, &["status", "--porcelain"]), "");
    assert_eq!(git_in(&r.root, &["rev-parse", "main"]), before);
    assert_eq!(git_in(&r.root, &["branch", "--list", BRANCH]), "");
    fs::remove_file(r.root.join(".git/hooks/pre-commit")).expect("rm");
    r.repo(&r.root, &["start", "D-1"]).expect("start again");
    assert!(worktree(&r).exists());
}

#[test]
fn a_claimed_task_with_no_branch_and_no_worktree_starts_again() {
    let r = repo();
    r.repo(&r.root, &["start", "D-1"]).expect("start");
    git_in(
        &r.root,
        &[
            "worktree",
            "remove",
            "--force",
            worktree(&r).to_str().expect("path"),
        ],
    );
    git_in(&r.root, &["branch", "-D", BRANCH]);
    assert_eq!(r.state("d-1-add-the-button.md"), "claimed");
    r.repo(&r.root, &["start", "D-1"]).expect("restart");
    assert!(worktree(&r).join("src/app.ts").exists());
    assert_eq!(r.state("d-1-add-the-button.md"), "claimed");
}

#[test]
fn a_claimed_task_whose_branch_lost_its_worktree_is_not_given_a_second_branch() {
    let r = repo();
    r.repo(&r.root, &["start", "D-1"]).expect("start");
    git_in(
        &r.root,
        &[
            "worktree",
            "remove",
            "--force",
            worktree(&r).to_str().expect("path"),
        ],
    );
    let again = r.repo(&r.root, &["start", "D-1"]).expect_err("branch");
    assert!(
        again.contains(BRANCH) && again.contains("git worktree add"),
        "{again}"
    );
    assert_eq!(git_in(&r.root, &["branch", "--list", "fix/*"]), "");
}

#[test]
fn a_start_whose_worktree_cannot_be_made_leaves_no_branch_and_the_task_open() {
    let r = repo();
    fs::write(r.dir.path().join("repo.worktrees"), "in the way").expect("block");
    let failed = r.repo(&r.root, &["start", "D-1"]).expect_err("worktree");
    assert!(failed.contains("the task is open again"), "{failed}");
    assert_eq!(git_in(&r.root, &["branch", "--list", BRANCH]), "");
    assert_eq!(r.state("d-1-add-the-button.md"), "open");
    assert_eq!(git_in(&r.root, &["status", "--porcelain"]), "");
    assert_eq!(
        r.subjects("main")[..3],
        ["records: D-1 freed", "records: D-1 claimed", "base"]
    );
    fs::remove_file(r.dir.path().join("repo.worktrees")).expect("rm");
    r.repo(&r.root, &["start", "D-1"]).expect("start again");
}

#[test]
fn a_failed_worktree_never_rewrites_main_and_an_edit_to_a_tracked_file_survives() {
    let r = repo();
    fs::write(r.dir.path().join("repo.worktrees"), "in the way").expect("block");
    let hook = r.root.join(".git/hooks/post-commit");
    let edit = r.root.join("src/app.ts");
    let script = format!(
        "#!/bin/sh\necho 'export const app = 9;' > {}\n",
        edit.display()
    );
    fs::write(&hook, script).expect("hook");
    fs::set_permissions(&hook, std::os::unix::fs::PermissionsExt::from_mode(0o755)).expect("chmod");
    let _ = r.repo(&r.root, &["start", "D-1"]);
    assert_eq!(
        fs::read_to_string(&edit).expect("read"),
        "export const app = 9;\n"
    );
    assert_eq!(r.state("d-1-add-the-button.md"), "open");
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
    let short = git_in(&r.root, &["rev-parse", "--short", "main"]);
    assert_eq!(
        out.trim_end().lines().last(),
        Some(format!("landed D-1 as {short}").as_str()),
        "{out}"
    );
    assert_eq!(
        r.subjects("main")[..2],
        ["D-1 Add the button", "records: D-1 claimed"]
    );
    let closed = git_in(
        &r.root,
        &[
            "show",
            "main:records/tasks/d/0-999/0-99/d-1-add-the-button.md",
        ],
    );
    assert!(closed.contains("state: \"done\""), "{closed}");
    assert!(closed.ends_with(": the button is there"), "{closed}");
    assert_eq!(
        fs::read_to_string(r.root.join("src/app.ts")).expect("read"),
        "export const app = 3;\n"
    );
    assert_eq!(r.state("d-1-add-the-button.md"), "done");
    assert_eq!(git_in(&r.root, &["branch", "--list", BRANCH]), "");
    assert!(!tree.exists());
}

#[test]
fn land_records_every_path_the_result_names_that_the_branch_brought() {
    let r = repo();
    r.repo(&r.root, &["start", "D-1"]).expect("start");
    let tree = worktree(&r);
    r.commit_in(&tree, "src/app.ts", "export const app = 2;\n");
    r.approve("D-1");
    r.repo(&tree, &["land", "D-1", "Added; src/app.ts, src/gone.ts"])
        .expect("land");
    let task = fs::read_to_string(
        r.root
            .join("records/tasks/d/0-999/0-99/d-1-add-the-button.md"),
    )
    .expect("read");
    let header = task.split("---").nth(1).expect("header");
    assert!(header.contains("src/app.ts"), "{header}");
    assert!(!header.contains("gone.ts"), "{header}");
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
    assert!(red.contains("failed step: just check fails"), "{red}");
    assert!(red.contains("stub check output: a test failed"), "{red}");
    let last = red.trim_end().lines().last().expect("last");
    assert!(last.starts_with("not landed: just check fails"), "{red}");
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
    let squash = r.subjects("main")[0].clone();
    assert_eq!(squash, "D-1 Add the button");
    let status = git_in(&r.root, &["show", "HEAD:docs/status.md"]);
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
    let file = "records/tasks/d/0-999/0-99/d-2-fix-the-crash.md";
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
    let squash = git_in(&r.root, &["show", "main:records/tasks/README.md"]);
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
    r.repo(
        &r.root,
        &["review", "D-1", "changes", "MUST FIX\n1. rename it"],
    )
    .expect("changes");
    let asked = r.repo(&r.root, &["land", "D-1", "x"]).expect_err("changes");
    assert!(asked.contains("asks for changes"), "{asked}");
    r.approve("D-1");
    let head = git_in(&tree, &["rev-parse", "HEAD"]);
    let note = git_in(&tree, &["notes", "--ref", "review", "show", &head]);
    assert_eq!(note, "approve task=D-1 round=1 must=0 should=0\nreads well");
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
fn land_takes_a_large_squash_without_a_size_warning() {
    let r = repo();
    r.repo(&r.root, &["start", "D-1"]).expect("start");
    let tree = worktree(&r);
    let big = "x\n".repeat(401);
    r.commit_in(&tree, "src/big.ts", &big);
    r.approve("D-1");
    let out = crate::support::run(&tree, &r.bin(), &["land", "D-1", "x"], &[]);
    assert!(out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(!err.contains("warning"), "{err}");
}
