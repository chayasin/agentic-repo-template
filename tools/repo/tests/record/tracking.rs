use crate::common::{repo, write};
use crate::support::*;
use std::fs;
use std::path::Path;

fn task_file(root: &std::path::Path, id: &str) -> String {
    let path = file_named(root, "records/tasks", &format!("{id}-"));
    fs::read_to_string(path.expect("task file")).expect("read")
}

fn goal_with_two_children() -> tempfile::TempDir {
    let dir = records();
    let root = dir.path();
    ok(root, &["task", "M1", "The goal"]);
    ok(root, &["task", "M1", "First child", "--parent", "feat-2"]);
    ok(root, &["task", "M1", "Second child", "--parent", "feat-2"]);
    dir
}

#[test]
fn a_child_names_its_goal_and_a_missing_goal_or_a_fourth_level_is_refused() {
    let dir = goal_with_two_children();
    let root = dir.path();
    assert!(task_file(root, "feat-3").contains("parent: \"feat-2\""));
    assert!(fails(root, &["task", "M1", "x", "--parent", "feat-9"]).contains("no task feat-9"));
    ok(root, &["task", "M1", "Level two", "--parent", "feat-3"]);
    ok(root, &["task", "M1", "Level three", "--parent", "feat-5"]);
    let deep = fails(root, &["task", "M1", "Too deep", "--parent", "feat-6"]);
    assert!(deep.contains("at most 3"), "{deep}");
    assert_eq!(git(root, &["status", "--porcelain"]), "");
}

#[test]
fn a_goal_is_not_done_while_a_child_is_open() {
    let dir = goal_with_two_children();
    let root = dir.path();
    let refused = fails(root, &["done", "feat-2", "all of it"]);
    assert!(
        refused.contains("feat-2 is a goal with open tasks: feat-3, feat-4"),
        "{refused}"
    );
    ok(root, &["done", "feat-3", "one"]);
    ok(root, &["done", "feat-4", "two"]);
    ok(root, &["done", "feat-2", "all of it"]);
    assert!(task_file(root, "feat-2").contains("state: \"done\""));
}

#[test]
fn parent_moves_tasks_under_a_goal_and_refuses_a_cycle_itself_or_a_stranger() {
    let dir = records();
    let root = dir.path();
    ok(root, &["task", "M1", "Goal"]);
    ok(root, &["task", "M1", "Other"]);
    let said = ok(root, &["parent", "feat-2", "D-1", "feat-3"]);
    assert!(said.starts_with("wrote records/tasks"), "{said}");
    assert_eq!(subject(root), "records: feat-2 holds D-1, feat-3");
    assert!(task_file(root, "feat-3").contains("parent: \"feat-2\""));
    assert!(fails(root, &["parent", "D-1", "feat-2"]).contains("cycle"));
    assert!(fails(root, &["parent", "feat-2", "feat-2"]).contains("own goal"));
    assert!(fails(root, &["parent", "feat-9", "D-1"]).contains("no task feat-9"));
    assert!(fails(root, &["parent", "feat-2", "feat-9"]).contains("no task feat-9"));
    assert!(fails(root, &["parent", "feat-2", "--now"]).contains("unknown flag"));
    assert_eq!(git(root, &["status", "--porcelain"]), "");
}

#[test]
fn the_check_fails_a_missing_parent_a_cycle_a_fourth_goal_and_a_bad_date() {
    let dir = records();
    let root = dir.path();
    let bad = [
        ("d-2-a.md", "D-2", "D-9", "2026-12-01"),
        ("d-3-b.md", "D-3", "D-4", "nope"),
        ("d-4-c.md", "D-4", "D-3", "2026-12-01"),
        ("d-11-f.md", "D-11", "", "2026-12-01"),
        ("d-12-g.md", "D-12", "D-11", "2026-12-01"),
        ("d-13-h.md", "D-13", "D-12", "2026-12-01"),
        ("d-14-i.md", "D-14", "D-13", "2026-12-01"),
        ("d-15-j.md", "D-15", "D-14", "2026-12-01"),
    ];
    for (file, id, parent, opened) in bad {
        let text = format!(
            "---\nid: \"{id}\"\nmilestone: \"M1\"\nstate: \"open\"\ntitle: \"T\"\nresult: \"\"\nfrom: []\nblocked_by: []\nparent: \"{parent}\"\nopened: \"{opened}\"\n---\n# {id} — T\n"
        );
        write(root, &format!("records/tasks/d/0-999/0-99/{file}"), &text);
    }
    let out = repo(root, &["check"]).1;
    assert!(!out.contains("d-14-i.md  S-5"), "{out}");
    for want in [
        "d-2-a.md  S-5  the parent D-9 is not a task",
        "d-3-b.md  S-5  D-3 sits in a cycle of parents",
        "d-3-b.md  S-5  opened is not a date (YYYY-MM-DD)",
        "d-4-c.md  S-5  D-4 sits in a cycle of parents",
        "d-15-j.md  S-5  4 goals above it; goals nest at most 3 deep",
    ] {
        assert!(out.contains(want), "{want}\n{out}");
    }
}

#[test]
fn progress_gives_the_milestones_the_goal_tree_what_is_left_and_json_for_scripts() {
    let dir = goal_with_two_children();
    let root = dir.path();
    ok(root, &["done", "feat-3", "one"]);
    let out = ok(root, &["progress"]);
    assert!(out.starts_with("progress all ("), "{out}");
    assert!(out.contains("M1\tDesign\t1/3\t"), "{out}");
    assert!(out.contains("feat-2\topen\t1/2\t-\tThe goal"), "{out}");
    assert!(out.contains("no goal in M1: D-1"), "{out}");
    assert!(out.contains("blocked: none"), "{out}");
    assert!(out.contains("timeline: done per day from"), "{out}");
    assert!(out.contains("rate "), "{out}");
}

#[test]
fn a_milestone_counts_open_tasks_waiting_on_an_open_task_or_the_owner_as_blocked() {
    let dir = goal_with_two_children();
    let root = dir.path();
    let path = root.join(dated("records/tasks", "feat-3-first-child.md"));
    let text = fs::read_to_string(&path).expect("read");
    fs::write(
        &path,
        text.replace("blocked_by: []", "blocked_by: [\"feat-4\"]"),
    )
    .expect("write");
    let path = root.join(dated("records/tasks", "feat-4-second-child.md"));
    let text = fs::read_to_string(&path).expect("read");
    fs::write(
        &path,
        text.replace("blocked_by: []", "blocked_by: [\"owner\"]"),
    )
    .expect("write");
    let json = ok(root, &["progress", "--json"]);
    let value: serde_json::Value = serde_json::from_str(&json).expect("json");
    assert_eq!(value["milestones"][0]["blocked"], 2, "{json}");
    assert_eq!(value["milestones"][0]["open"], 3, "{json}");
}

#[test]
fn progress_json_is_for_scripts() {
    let dir = goal_with_two_children();
    let root = dir.path();
    ok(root, &["done", "feat-3", "one"]);
    let json = ok(root, &["progress", "--json"]);
    let value: serde_json::Value = serde_json::from_str(&json).expect("json");
    assert_eq!(value["milestones"][0]["done"], 1);
    assert_eq!(value["tree"][0]["id"], "feat-2");
    assert_eq!(
        value["timeline"]["per_day"].as_array().map(Vec::len),
        Some(14)
    );
}

#[test]
fn progress_of_an_id_gives_that_subtree_and_an_unknown_id_is_refused() {
    let dir = goal_with_two_children();
    let root = dir.path();
    let out = ok(root, &["progress", "feat-2"]);
    assert!(out.starts_with("progress feat-2 ("), "{out}");
    assert!(out.contains("tree: id\tstate\ttasks\tsteps\ttitle\nfeat-2\topen\t0/2\t-\tThe goal\n  feat-3\topen\t0/1\t-\tFirst child"), "{out}");
    assert!(!out.contains("D-1\t"), "{out}");
    assert!(!out.contains("owner waits"), "{out}");
    assert!(ok(root, &["progress", "M1"]).contains("progress M1 ("));
    assert!(fails(root, &["progress", "D-99"]).contains("no milestone or task D-99"));
    assert!(fails(root, &["progress", "--colour"]).contains("unknown flag --colour"));
}

#[test]
fn steps_are_counted_in_the_tree_and_a_claimed_task_shows_its_age() {
    let dir = goal_with_two_children();
    let root = dir.path();
    let path = root.join(dated("records/tasks", "feat-3-first-child.md"));
    let mut text = fs::read_to_string(&path).expect("read");
    text = text.replace(
        "state: \"open\"",
        "state: \"claimed\"\nstarted: \"2020-01-01\"",
    );
    text.push_str("\n## Steps\n\n- [x] a\n- [ ] b\n- [ ] c\n");
    fs::write(&path, text).expect("write");
    let out = ok(root, &["progress"]);
    assert!(out.contains("feat-2\topen\t0/2\t1/3\tThe goal"), "{out}");
    let flight = out
        .lines()
        .find(|l| l.starts_with("feat-3\tfeat-2\t"))
        .expect("in flight");
    assert!(
        flight.contains("\t1/3\tFirst child") && !flight.contains("?"),
        "{flight}"
    );
}

#[test]
fn the_milestone_list_and_the_status_show_the_goal_tree() {
    let dir = goal_with_two_children();
    let root = dir.path();
    let list = fs::read_to_string(root.join("records/tasks/m1-design.md")).expect("list");
    assert!(list.contains("## [feat-2]("), "{list}");
    assert!(list.contains("The goal: 0/2 tasks"), "{list}");
    assert!(list.contains("- [ ] **[feat-3]("), "{list}");
    let status = fs::read_to_string(root.join("docs/status.md")).expect("status");
    assert!(status.contains("## Progress"), "{status}");
    assert!(
        status.contains("- **M1 Design**: 0/3 tasks done, 0 in flight"),
        "{status}"
    );
    assert!(status.contains("The goal: 0/2 tasks"), "{status}");
}

fn commit_on(root: &std::path::Path, message: &str, date: &str) {
    git(root, &["add", "-A"]);
    let out = std::process::Command::new("git")
        .args(["commit", "-q", "-m", message])
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@t")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@t")
        .env("GIT_AUTHOR_DATE", date)
        .env("GIT_COMMITTER_DATE", date)
        .current_dir(root)
        .output()
        .expect("git");
    assert!(out.status.success(), "{}", text(&out.stderr));
}

fn grouped(id: &str, state: &str) -> String {
    format!(
        "---\nid: \"{id}\"\nmilestone: \"M1\"\nstate: \"{state}\"\ntitle: \"T\"\nresult: \"\"\nfrom: []\nblocked_by: []\ngroup: \"What to build\"\n---\n# {id} — T\n"
    )
}

fn opened_in(root: &Path, name: &str) -> bool {
    let path = root.join("records/tasks/d/0-999/0-99").join(name);
    fs::read_to_string(path).is_ok_and(|text| text.contains("opened: \"20"))
}

#[test]
fn migrate_tracking_makes_goals_of_groups_and_fills_the_dates_from_git_once() {
    let dir = records();
    let root = dir.path();
    let (two, three) = (
        "records/tasks/d/0-999/0-99/d-2-a.md",
        "records/tasks/d/0-999/0-99/d-3-b.md",
    );
    write(root, two, &grouped("D-2", "open"));
    write(root, three, &grouped("D-3", "open"));
    commit_on(root, "records: D-2, D-3 opened", "2026-12-01T10:00:00Z");
    write(root, three, &grouped("D-3", "claimed"));
    commit_on(root, "records: D-3 claimed", "2026-12-03T10:00:00Z");
    let said = ok(root, &["migrate-tracking"]);
    assert!(said.contains("1 goals made from groups"), "{said}");
    assert!(subject(root).starts_with("records: tasks tracked as a tree"));
    let a = fs::read_to_string(root.join(two)).expect("read");
    let b = fs::read_to_string(root.join(three)).expect("read");
    assert!(
        a.contains("parent: \"goal-4\"") && !a.contains("group"),
        "{a}"
    );
    assert!(
        a.contains("opened: \"2026-12-01\"") && !a.contains("started"),
        "{a}"
    );
    assert!(
        b.contains("opened: \"2026-12-01\"") && b.contains("started: \"2026-12-03\""),
        "{b}"
    );
    let goal = task_file(root, "goal-4");
    assert!(
        goal.contains("title: \"What to build\"") && goal.contains("opened: \"20"),
        "{goal}"
    );
    assert!(opened_in(root, "d-1-first.md"));
    let before = git(root, &["rev-parse", "HEAD"]);
    ok(root, &["migrate-tracking"]);
    assert_eq!(git(root, &["rev-parse", "HEAD"]), before);
    assert!(ok(root, &["progress"]).contains("goal-4\topen\t0/2\t-\tWhat to build"));
}

#[test]
fn migrate_tracking_starts_a_done_task_never_claimed_on_its_done_date_and_fills_it_again_later() {
    let dir = records();
    let root = dir.path();
    let path = "records/tasks/d/0-999/0-99/d-2-a.md";
    let text = "---\nid: \"D-2\"\nmilestone: \"M1\"\nstate: \"done\"\ntitle: \"T\"\nresult: \"ok\"\nfrom: []\nblocked_by: []\ndone: \"2026-12-05\"\nopened: \"2026-12-01\"\n---\n# D-2 — T\n";
    write(root, path, text);
    commit_on(root, "records: D-2 done", "2026-12-05T10:00:00Z");
    ok(root, &["migrate-tracking"]);
    let read = fs::read_to_string(root.join(path)).expect("read");
    assert!(read.contains("started: \"2026-12-05\""), "{read}");
    let before = git(root, &["rev-parse", "HEAD"]);
    ok(root, &["migrate-tracking"]);
    assert_eq!(git(root, &["rev-parse", "HEAD"]), before);
}

#[test]
fn claim_dates_started_and_done_dates_both_and_a_goal_cannot_be_opened_done_over_open_tasks() {
    let dir = goal_with_two_children();
    let root = dir.path();
    ok(
        root,
        &["task", "M1", "Claimed", "--parent", "feat-2", "--claim"],
    );
    let claimed = task_file(root, "feat-5");
    assert!(
        claimed.contains("state: \"claimed\"") && claimed.contains("started: \"20"),
        "{claimed}"
    );
    assert!(claimed.contains("parent: \"feat-2\""), "{claimed}");
    ok(root, &["task", "M1", "Quick", "--done", "it is so"]);
    let quick = task_file(root, "feat-6");
    assert!(
        quick.contains("state: \"done\"")
            && quick.contains("started: \"20")
            && quick.contains("\ndone: \"20"),
        "{quick}"
    );
    let refused = fails(
        root,
        &["task", "M1", "Whole", "--done", "x", "--parent", "feat-9"],
    );
    assert!(refused.contains("no task feat-9"), "{refused}");
}

#[test]
fn progress_takes_a_milestone_in_either_case_and_a_word_id_as_written() {
    let dir = goal_with_two_children();
    let root = dir.path();
    assert!(ok(root, &["progress", "m1"]).starts_with("progress M1 ("));
    assert!(ok(root, &["progress", "feat-2"]).starts_with("progress feat-2 ("));
    assert!(ok(root, &["progress", "d-1"]).starts_with("progress D-1 ("));
}
