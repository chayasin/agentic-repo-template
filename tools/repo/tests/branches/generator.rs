use crate::support::{git_in, repo, write};
use std::fs;

fn worktree(r: &crate::support::Repo) -> std::path::PathBuf {
    r.dir.path().join("repo.worktrees/d-1")
}

fn failing_generator(body: &str) -> (crate::support::Repo, std::path::PathBuf) {
    let r = repo();
    r.repo(&r.root, &["start", "D-1"]).expect("start");
    let tree = worktree(&r);
    write(&tree, "own-lists.sh", body);
    fs::set_permissions(
        tree.join("own-lists.sh"),
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .expect("chmod");
    git_in(&tree, &["add", "-A"]);
    git_in(&tree, &["commit", "-q", "-m", "work"]);
    (r, tree)
}

fn unchanged_after_failed_land(body: &str) {
    let (r, tree) = failing_generator(body);
    let head = git_in(&r.root, &["rev-parse", "HEAD"]);
    r.approve("D-1");
    let err = r.repo(&tree, &["land", "D-1", "done"]).expect_err("land");
    let last = err.trim_end().lines().last().unwrap_or("").to_owned();
    assert!(last.starts_with("not landed: "), "{err}");
    assert_eq!(git_in(&r.root, &["rev-parse", "HEAD"]), head);
    assert_eq!(git_in(&r.root, &["status", "--porcelain"]), "");
    assert_eq!(r.state("d-1-add-the-button.md"), "claimed");
}

#[test]
fn a_failing_generator_in_the_squash_leaves_main_as_it_was() {
    unchanged_after_failed_land("#!/bin/sh\nexit 1\n");
}

#[test]
fn a_failing_generator_after_the_task_closes_leaves_main_as_it_was() {
    unchanged_after_failed_land(
        "#!/bin/sh\n\"$REPO_BIN\" lists\n! grep -q 'state: \"done\"' records/tasks/d/0-999/0-99/d-1-*.md\n",
    );
}

#[test]
fn a_failed_squash_leaves_no_stray_record_file_for_the_next_land() {
    unchanged_after_failed_land(
        "#!/bin/sh\n\"$REPO_BIN\" lists\nmkdir -p records/tasks/done\necho stray > records/tasks/done/stray.md\nexit 1\n",
    );
}
