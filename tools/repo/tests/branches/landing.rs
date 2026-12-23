use crate::support::{Repo, git_in, repo};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

fn started(r: &Repo, id: &str, file: &str) -> PathBuf {
    r.repo(&r.root, &["start", id]).expect("start");
    let tree = r
        .dir
        .path()
        .join(format!("repo.worktrees/{}", id.to_lowercase()));
    r.commit_in(&tree, file, &format!("export const x = \"{id}\";\n"));
    r.approve(id);
    tree
}

fn wait_for(path: &Path) {
    let until = Instant::now() + Duration::from_secs(120);
    while !path.exists() {
        assert!(Instant::now() < until, "{} never appeared", path.display());
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn hold(r: &Repo, id: &str, signal: &Path, go: &Path) -> Result<String, String> {
    r.with_env(
        &r.root,
        &["land", id, "x"],
        &[
            ("STUB_SIGNAL", &signal.to_string_lossy()),
            ("STUB_WAIT", &go.to_string_lossy()),
        ],
    )
}

#[test]
fn a_records_command_runs_while_a_land_checks_and_the_land_still_lands() {
    let r = repo();
    started(&r, "D-1", "src/one.ts");
    let (signal, go) = (r.dir.path().join("signal"), r.dir.path().join("go"));
    std::thread::scope(|scope| {
        let landing = scope.spawn(|| hold(&r, "D-1", &signal, &go));
        wait_for(&signal);
        let made = r.repo(&r.root, &["task", "M1", "Later work"]);
        fs::write(&go, "").expect("go");
        made.expect("the records lock is free during the check");
        landing.join().expect("join").expect("lands");
    });
    assert_eq!(r.state("d-1-add-the-button.md"), "done");
    let subjects = r.subjects("main");
    assert!(subjects.iter().any(|s| s == "records: feat-3 opened"));
    assert!(subjects.iter().any(|s| s == "D-1 Add the button"));
}

#[test]
fn two_lands_at_once_run_one_after_the_other() {
    let r = repo();
    started(&r, "D-1", "src/one.ts");
    started(&r, "D-2", "src/two.ts");
    let (signal, go) = (r.dir.path().join("signal"), r.dir.path().join("go"));
    let second = r.dir.path().join("second");
    std::thread::scope(|scope| {
        let first = scope.spawn(|| hold(&r, "D-1", &signal, &go));
        wait_for(&signal);
        let other = scope.spawn(|| {
            r.with_env(
                &r.root,
                &["land", "D-2", "x"],
                &[("STUB_SIGNAL", &second.to_string_lossy())],
            )
        });
        std::thread::sleep(Duration::from_millis(1500));
        assert!(!second.exists(), "the second land checked beside the first");
        fs::write(&go, "").expect("go");
        first.join().expect("join").expect("first lands");
        other.join().expect("join").expect("second lands");
    });
    assert_eq!(r.state("d-1-add-the-button.md"), "done");
    assert_eq!(r.state("d-2-fix-the-crash.md"), "done");
    let squashes: Vec<String> = r
        .subjects("main")
        .into_iter()
        .filter(|s| s.starts_with("D-1 ") || s.starts_with("D-2 "))
        .collect();
    assert_eq!(squashes, ["D-2 Fix the crash", "D-1 Add the button"]);
    assert_eq!(git_in(&r.root, &["status", "--porcelain"]), "");
}

#[test]
fn a_land_that_waits_longer_than_the_setting_refuses_and_changes_nothing() {
    let r = repo();
    let settings = "docs/conventions/settings.yaml";
    let text = fs::read_to_string(r.root.join(settings)).expect("settings");
    r.commit_in(
        &r.root,
        settings,
        &text.replace("landWaitMinutes: 60", "landWaitMinutes: 0"),
    );
    started(&r, "D-1", "src/one.ts");
    started(&r, "D-2", "src/two.ts");
    let (signal, go) = (r.dir.path().join("signal"), r.dir.path().join("go"));
    std::thread::scope(|scope| {
        let first = scope.spawn(|| hold(&r, "D-1", &signal, &go));
        wait_for(&signal);
        let err = r.repo(&r.root, &["land", "D-2", "x"]).expect_err("busy");
        fs::write(&go, "").expect("go");
        assert!(err.contains("another land is running"), "{err}");
        assert!(err.contains("not landed"), "{err}");
        first.join().expect("join").expect("first lands");
    });
    assert_eq!(r.state("d-2-fix-the-crash.md"), "claimed");
}

#[test]
fn a_review_gives_a_verdict_and_lands_nothing() {
    let r = repo();
    started(&r, "D-1", "src/one.ts");
    let main = git_in(&r.root, &["rev-parse", "main"]);
    r.repo(&r.root, &["review", "D-1", "approve", "reads well"])
        .expect("review");
    assert_eq!(git_in(&r.root, &["rev-parse", "main"]), main);
    assert_eq!(r.state("d-1-add-the-button.md"), "claimed");
    let branch = git_in(&r.root, &["branch", "--list", "feature/d-1-add-the-button"]);
    assert!(branch.contains("feature/d-1-add-the-button"));
}

#[test]
fn the_generated_status_ignores_local_branches_and_review_notes_and_branches_shows_the_approved() {
    let r = repo();
    r.repo(&r.root, &["start", "D-1"]).expect("start");
    let before = fs::read_to_string(r.root.join("docs/status.md")).expect("status");
    started_review(&r);
    r.repo(&r.root, &["lists"]).expect("lists");
    assert_eq!(git_in(&r.root, &["status", "--porcelain"]), "");
    let after = fs::read_to_string(r.root.join("docs/status.md")).expect("status");
    assert_eq!(before, after);
    let shown = r.repo(&r.root, &["branches"]).expect("branches");
    let line = shown
        .lines()
        .find(|l| l.starts_with("feature/d-1"))
        .expect("line");
    assert!(line.contains(", approved"), "{shown}");
}

fn started_review(r: &Repo) {
    let tree = r.dir.path().join("repo.worktrees/d-1");
    r.commit_in(&tree, "src/one.ts", "export const x = 1;\n");
    r.approve("D-1");
}

#[test]
fn a_settings_file_without_land_wait_minutes_still_lands_with_the_default() {
    let r = repo();
    let settings = "docs/conventions/settings.yaml";
    let text = fs::read_to_string(r.root.join(settings)).expect("settings");
    let without: String = text
        .lines()
        .filter(|l| !l.trim_start().starts_with("landWaitMinutes:"))
        .map(|l| format!("{l}\n"))
        .collect();
    assert_ne!(text, without);
    r.commit_in(&r.root, settings, &without);
    started(&r, "D-1", "src/one.ts");
    r.repo(&r.root, &["land", "D-1", "x"]).expect("lands");
    assert_eq!(r.state("d-1-add-the-button.md"), "done");
}

#[test]
fn a_goal_with_an_open_task_is_refused_before_the_rebase_and_the_check() {
    let r = repo();
    started(&r, "D-1", "src/one.ts");
    r.repo(&r.root, &["parent", "D-1", "D-2"]).expect("parent");
    let signal = r.dir.path().join("signal");
    let refused = r
        .with_env(
            &r.root,
            &["land", "D-1", "x"],
            &[("STUB_SIGNAL", &signal.to_string_lossy())],
        )
        .expect_err("refused");
    assert!(
        refused.contains("D-1 is a goal with open tasks: D-2"),
        "{refused}"
    );
    assert!(!signal.exists(), "the check ran");
    assert_eq!(r.state("d-1-add-the-button.md"), "claimed");
}
