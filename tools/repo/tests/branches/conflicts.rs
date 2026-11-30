use crate::support::{git_in, repo};

fn started(r: &crate::support::Repo, id: &str) -> std::path::PathBuf {
    r.repo(&r.root, &["start", id]).expect("start");
    r.dir
        .path()
        .join(format!("repo.worktrees/{}", id.to_lowercase()))
}

#[test]
fn land_refuses_when_main_moved_after_the_check_and_leaves_everything_as_it_was() {
    let r = repo();
    let tree = started(&r, "D-1");
    r.commit_in(&tree, "src/app.ts", "export const app = 2;\n");
    let root = r.root.to_string_lossy().into_owned();
    let branch = git_in(&r.root, &["rev-parse", "feature/d-1-add-the-button"]);
    r.approve("D-1");
    let err = r
        .with_env(&r.root, &["land", "D-1", "x"], &[("STUB_MOVE", &root)])
        .expect_err("moved");
    assert!(err.contains("land it again"), "{err}");
    assert_eq!(r.subjects("main")[0], "moved");
    assert_eq!(r.state("d-1-add-the-button.md"), "claimed");
    assert_eq!(
        git_in(&r.root, &["rev-parse", "feature/d-1-add-the-button"]),
        branch
    );
}

#[test]
fn land_refuses_a_branch_that_does_not_rebase_and_changes_nothing() {
    let r = repo();
    let tree = started(&r, "D-1");
    r.commit_in(&tree, "src/app.ts", "export const app = 2;\n");
    r.commit_in(&r.root, "src/app.ts", "export const app = 3;\n");
    let main = git_in(&r.root, &["rev-parse", "main"]);
    let branch = git_in(&r.root, &["rev-parse", "feature/d-1-add-the-button"]);
    r.approve("D-1");
    let err = r
        .repo(&r.root, &["land", "D-1", "x"])
        .expect_err("conflict");
    assert!(err.contains("does not rebase cleanly"), "{err}");
    assert_eq!(git_in(&r.root, &["rev-parse", "main"]), main);
    assert_eq!(
        git_in(&r.root, &["rev-parse", "feature/d-1-add-the-button"]),
        branch
    );
    assert_eq!(git_in(&tree, &["status", "--porcelain"]), "");
    assert!(tree.exists());
}

#[test]
fn a_hotfix_that_conflicts_on_main_leaves_main_unchanged_and_says_what_to_do() {
    let r = repo();
    git_in(&r.root, &["tag", "-a", "v1.0.0", "-m", "v1.0.0"]);
    r.commit_in(&r.root, "src/app.ts", "export const app = 2;\n");
    r.repo(&r.root, &["hotfix", "D-2", "1.0"]).expect("hotfix");
    let tree = r.dir.path().join("repo.worktrees/d-2");
    r.commit_in(&tree, "src/app.ts", "export const app = 5;\n");
    let main = git_in(&r.root, &["rev-parse", "main"]);
    r.approve("D-2");
    let err = r.repo(&r.root, &["land", "D-2", "x"]).expect_err("pick");
    assert!(err.contains("main is unchanged"), "{err}");
    assert!(err.contains("git cherry-pick -x"), "{err}");
    assert_eq!(git_in(&r.root, &["rev-parse", "main"]), main);
    assert_eq!(git_in(&r.root, &["status", "--porcelain"]), "");
    assert_eq!(r.subjects("release/1.0")[0], "D-2 Fix the crash");
}

#[test]
fn a_retry_after_lands_own_rebase_needs_no_new_review() {
    let r = repo();
    let tree = started(&r, "D-1");
    r.commit_in(&tree, "src/app.ts", "export const app = 2;\n");
    r.commit_in(&r.root, "src/other.ts", "export const other = 1;\n");
    r.approve("D-1");
    let root = r.root.to_string_lossy().into_owned();
    r.with_env(&r.root, &["land", "D-1", "x"], &[("STUB_MOVE", &root)])
        .expect_err("moved");
    r.repo(&r.root, &["land", "D-1", "x"]).expect("retry");
    assert_eq!(r.state("d-1-add-the-button.md"), "done");
}

#[test]
fn a_commit_added_during_the_check_is_not_landed_unreviewed() {
    let r = repo();
    let tree = started(&r, "D-1");
    r.commit_in(&tree, "src/app.ts", "export const app = 2;\n");
    r.approve("D-1");
    let path = tree.to_string_lossy().into_owned();
    let err = r
        .with_env(&r.root, &["land", "D-1", "x"], &[("STUB_MOVE", &path)])
        .expect_err("unreviewed");
    assert!(err.contains("has no approval"), "{err}");
    assert_eq!(r.state("d-1-add-the-button.md"), "claimed");
}
