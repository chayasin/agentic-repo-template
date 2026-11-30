use crate::support::{git_in, repo};

#[test]
fn release_tags_main_with_the_tasks_that_landed_in_order_and_refuses_a_version_out_of_order() {
    let r = repo();
    r.repo(&r.root, &["start", "D-1"]).expect("start");
    let tree = r.dir.path().join("repo.worktrees/d-1");
    r.commit_in(&tree, "src/app.ts", "export const app = 2;\n");
    r.approve("D-1");
    r.repo(&r.root, &["land", "D-1", "done"]).expect("land");
    let early = r
        .repo(&r.root, &["release", "1.0.0"])
        .expect_err("rc first");
    assert!(early.contains("tag v1.0.0-rc.1 first"), "{early}");
    r.repo(&r.root, &["release", "1.0.0-rc.1"]).expect("rc");
    let tried = git_in(&r.root, &["rev-parse", "HEAD"]);
    r.commit_in(&r.root, "src/app.ts", "export const app = 9;\n");
    let out = r.repo(&r.root, &["release", "1.0.0"]).expect("final");
    assert!(out.contains("tagged v1.0.0, 1 task(s)"), "{out}");
    assert_eq!(git_in(&r.root, &["rev-parse", "v1.0.0^{commit}"]), tried);
    let message = git_in(&r.root, &["tag", "--list", "v1.0.0", "-n9"]);
    assert!(message.contains("- D-1 Add the button"), "{message}");
    let again = r.repo(&r.root, &["release", "1.0.0"]).expect_err("twice");
    assert!(again.contains("exists already"), "{again}");
    let patch = r.repo(&r.root, &["release", "1.0.1"]).expect_err("patch");
    assert!(patch.contains("tagged on release/1.0"), "{patch}");
    let bad = r.repo(&r.root, &["release", "1.0"]).expect_err("bad");
    assert!(bad.contains("not a version"), "{bad}");
}

#[test]
fn a_hotfix_starts_from_the_released_version_lands_on_its_release_branch_and_is_picked_onto_main() {
    let r = repo();
    git_in(&r.root, &["tag", "-a", "v1.0.0", "-m", "v1.0.0"]);
    r.commit_in(&r.root, "src/app.ts", "export const app = 2;\n");
    let out = r.repo(&r.root, &["hotfix", "D-2", "1.0"]).expect("hotfix");
    assert!(
        out.contains("hotfix/1.0/d-2-fix-the-crash from release/1.0"),
        "{out}"
    );
    let tree = r.dir.path().join("repo.worktrees/d-2");
    r.commit_in(&tree, "src/fix.ts", "export const fix = 1;\n");
    r.commit_in(&tree, "docs/adr/0003-three.md", "an adr\n");
    r.approve("D-2");
    let landed = r.repo(&r.root, &["land", "D-2", "no crash"]).expect("land");
    assert!(landed.contains("landed on release/1.0"), "{landed}");
    assert_eq!(r.subjects("release/1.0")[0], "D-2 Fix the crash");
    assert!(r.root.join("src/fix.ts").exists());
    let picked = git_in(&r.root, &["log", "-2", "--format=%B", "main"]);
    assert!(picked.contains("(cherry picked from commit"), "{picked}");
    assert_eq!(
        git_in(&r.root, &["show", "release/1.0:docs/status.md"]),
        git_in(&r.root, &["show", "v1.0.0:docs/status.md"])
    );
    assert_eq!(r.state("d-2-fix-the-crash.md"), "done");
    let none = r
        .repo(&r.root, &["hotfix", "D-1", "2.0"])
        .expect_err("no release");
    assert!(none.contains("no release v2.0.0"), "{none}");
}
