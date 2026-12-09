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

fn unchanged_after_failed_land(body: &str, squashed: bool) {
    let (r, tree) = failing_generator(body);
    let head = git_in(&r.root, &["rev-parse", "HEAD"]);
    r.approve("D-1");
    let err = r.repo(&tree, &["land", "D-1", "done"]).expect_err("land");
    let last = err.trim_end().lines().last().unwrap_or("").to_owned();
    if squashed {
        assert!(last.starts_with("landed D-1 as "), "{err}");
        assert!(last.contains("closing the task failed"), "{err}");
        assert!(last.contains("just done D-1"), "{err}");
    } else {
        assert!(last.starts_with("not landed: "), "{err}");
    }
    let moved = git_in(&r.root, &["rev-parse", "HEAD"]) != head;
    assert_eq!(moved, squashed);
    assert_eq!(git_in(&r.root, &["status", "--porcelain"]), "");
    assert_eq!(r.state("d-1-add-the-button.md"), "claimed");
}

#[test]
fn a_failing_generator_in_the_squash_leaves_main_as_it_was() {
    unchanged_after_failed_land("#!/bin/sh\nexit 1\n", false);
}

#[test]
fn a_failing_generator_after_the_task_closes_leaves_main_as_it_was() {
    unchanged_after_failed_land(
        "#!/bin/sh\n\"$REPO_BIN\" lists\n! grep -q 'state: \"done\"' records/tasks/d-1-*.md\n",
        true,
    );
}
