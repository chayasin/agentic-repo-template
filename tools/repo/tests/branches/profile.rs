use crate::support::{Repo, repo};
use std::fs;

const SETTINGS: &str = "docs/conventions/settings.yaml";

fn profile(r: &Repo, name: &str) {
    let text = fs::read_to_string(r.root.join(SETTINGS)).expect("settings");
    let set = text.replace("profile: balanced", &format!("profile: {name}"));
    assert_ne!(text, set);
    r.commit_in(&r.root, SETTINGS, &set);
}

fn calls(r: &Repo) -> std::path::PathBuf {
    r.dir.path().join("calls")
}

fn built(r: &Repo) {
    r.repo(&r.root, &["start", "D-1"]).expect("start");
    let tree = r.dir.path().join("repo.worktrees/d-1");
    r.commit_in(&tree, "docs/note.md", "a note\n");
}

#[test]
fn flow_shows_the_active_profile_and_each_knob_alone() {
    let r = repo();
    let all = r.repo(&r.root, &["flow"]).expect("flow");
    assert!(all.starts_with("profile balanced\n"), "{all}");
    assert!(all.contains("reviewHigh: opus"), "{all}");
    assert_eq!(
        r.repo(&r.root, &["flow", "rustAtLand"])
            .expect("one")
            .trim(),
        "scoped"
    );
    assert_eq!(
        r.repo(&r.root, &["flow", "quickPathMaxLines"])
            .expect("one")
            .trim(),
        "30"
    );
    let none = r.repo(&r.root, &["flow", "speed"]).expect_err("unknown");
    assert!(none.contains("no knob speed"), "{none}");
    profile(&r, "careful");
    assert_eq!(
        r.repo(&r.root, &["flow", "secondReviewer"])
            .expect("one")
            .trim(),
        "true"
    );
}

#[test]
fn a_profile_that_is_not_named_stops_a_land_before_it_changes_anything() {
    let r = repo();
    built(&r);
    r.approve("D-1");
    profile(&r, "reckless");
    let err = r.repo(&r.root, &["land", "D-1", "x"]).expect_err("unknown");
    assert!(err.contains("flow.profile is reckless"), "{err}");
    assert_eq!(r.state("d-1-add-the-button.md"), "claimed");
}

#[test]
fn the_careful_profile_checks_everything_at_land_and_before_an_approval() {
    let r = repo();
    profile(&r, "careful");
    built(&r);
    let log = calls(&r);
    let env = [("STUB_LOG", log.to_str().expect("path"))];
    r.with_env(&r.root, &["review", "D-1", "approve", "ok"], &env)
        .expect("approve");
    r.with_env(&r.root, &["land", "D-1", "x"], &env)
        .expect("land");
    let seen = fs::read_to_string(log).expect("log");
    let checks: Vec<&str> = seen.lines().filter(|l| l.starts_with("check")).collect();
    assert_eq!(checks, ["check", "check"], "{seen}");
}

#[test]
fn the_careful_profile_refuses_an_approval_while_the_full_check_is_red() {
    let r = repo();
    profile(&r, "careful");
    built(&r);
    let red = r
        .with_check(&r.root, &["review", "D-1", "approve", "ok"], "1")
        .expect_err("red");
    assert!(red.contains("green one only"), "{red}");
    r.with_check(
        &r.root,
        &["review", "D-1", "changes", "MUST FIX\n1. no"],
        "1",
    )
    .expect("changes need no green check");
}

#[test]
fn the_balanced_profile_checks_only_the_change_at_land_and_nothing_at_review() {
    let r = repo();
    built(&r);
    let log = calls(&r);
    let env = [("STUB_LOG", log.to_str().expect("path"))];
    r.with_env(&r.root, &["review", "D-1", "approve", "ok"], &env)
        .expect("approve");
    assert!(!log.exists());
    r.with_env(&r.root, &["land", "D-1", "x"], &env)
        .expect("land");
    assert_eq!(
        fs::read_to_string(log).expect("log").trim(),
        "check changed main"
    );
}

#[test]
fn the_careful_profile_refuses_an_approval_over_uncommitted_changes() {
    let r = repo();
    profile(&r, "careful");
    built(&r);
    let tree = r.dir.path().join("repo.worktrees/d-1");
    fs::write(tree.join("docs/note.md"), "edited, not committed\n").expect("edit");
    let dirty = r
        .repo(&r.root, &["review", "D-1", "approve", "ok"])
        .expect_err("dirty");
    assert!(dirty.contains("uncommitted changes"), "{dirty}");
}

fn without_flow(r: &Repo) -> String {
    let full = fs::read_to_string(r.root.join(SETTINGS)).expect("settings");
    let start = full.find("\nflow:").expect("flow");
    let end = full.find("\nenvironments:").expect("environments");
    r.commit_in(
        &r.root,
        SETTINGS,
        &format!("{}{}", &full[..start], &full[end..]),
    );
    full
}

#[test]
fn a_main_with_no_flow_takes_the_profile_from_the_branch_for_review_and_land() {
    let r = repo();
    let full = without_flow(&r);
    r.repo(&r.root, &["start", "D-1"]).expect("start");
    let tree = r.dir.path().join("repo.worktrees/d-1");
    let none = r.repo(&r.root, &["review", "D-1", "approve", "ok"]);
    assert!(none.expect_err("none").contains("no flow"));
    r.commit_in(
        &tree,
        SETTINGS,
        &full.replace("profile: balanced", "profile: careful"),
    );
    let log = calls(&r);
    let env = [("STUB_LOG", log.to_str().expect("path"))];
    r.with_env(&r.root, &["review", "D-1", "approve", "ok"], &env)
        .expect("approve");
    r.with_env(&r.root, &["land", "D-1", "x"], &env)
        .expect("land");
    let seen = fs::read_to_string(log).expect("log");
    let checks: Vec<&str> = seen.lines().filter(|l| l.starts_with("check")).collect();
    assert_eq!(checks, ["check", "check"], "{seen}");
    assert_eq!(r.state("d-1-add-the-button.md"), "done");
}

#[test]
fn a_branch_never_overrides_a_flow_that_main_has() {
    let r = repo();
    r.repo(&r.root, &["start", "D-1"]).expect("start");
    let tree = r.dir.path().join("repo.worktrees/d-1");
    let text = fs::read_to_string(r.root.join(SETTINGS)).expect("settings");
    r.commit_in(
        &tree,
        SETTINGS,
        &text.replace("profile: balanced", "profile: careful"),
    );
    let log = calls(&r);
    let env = [("STUB_LOG", log.to_str().expect("path"))];
    r.with_env(&r.root, &["review", "D-1", "approve", "ok"], &env)
        .expect("approve");
    assert!(!log.exists());
    r.with_env(&r.root, &["land", "D-1", "x"], &env)
        .expect("land");
    assert_eq!(
        fs::read_to_string(log).expect("log").trim(),
        "check changed main"
    );
}
