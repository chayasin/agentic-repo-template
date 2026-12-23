mod common;

use common::{repo, tree, write};
use std::path::Path;

fn problems(root: &Path, check: &str) -> Vec<String> {
    let (_, out) = repo(root, &["check"]);
    let tag = format!("  {check}  ");
    out.lines()
        .filter(|l| l.contains(&tag))
        .map(str::to_owned)
        .collect()
}

fn has(found: &[String], want: &str) {
    assert!(found.iter().any(|l| l.contains(want)), "{want}\n{found:#?}");
}

fn lacks(found: &[String], want: &str) {
    assert!(
        !found.iter().any(|l| l.contains(want)),
        "{want}\n{found:#?}"
    );
}

fn task(root: &Path, id: &str, head: &str, body: &str) {
    let kind = id.split('-').next().unwrap_or("feat");
    let text = format!(
        "---\nid: \"{id}\"\nkind: \"{kind}\"\nmilestone: M1\ntitle: X\n{head}---\n# {id} — X\n\n{body}"
    );
    write(root, &format!("records/tasks/2026/12/{id}-x.md"), &text);
}

#[test]
fn a_parent_is_a_goal_and_a_follow_up_ends_in_a_task_or_dropped() {
    let dir = tree();
    let r = dir.path();
    write(r, "records/tasks/README.md", "# T\n");
    let open = "state: open\nopened: \"2026-12-01\"\n";
    task(r, "goal-1", open, "");
    task(r, "feat-2", &format!("{open}parent: goal-1\n"), "");
    task(r, "feat-3", &format!("{open}parent: feat-2\n"), "");
    let follow = "## Follow-ups\n\n- Fix the thing → feat-9\n- Drop it\n  for now → dropped\n- Vague, later\n";
    task(r, "feat-4", open, follow);
    let found = problems(r, "S-5");
    has(
        &found,
        "feat-3-x.md  S-5  the parent feat-2 is of kind feat; a parent is a goal",
    );
    lacks(&found, "feat-2-x.md  S-5  the parent");
    has(
        &found,
        "feat-4-x.md  S-5  the follow-up \"Vague, later\" ends in neither",
    );
    lacks(&found, "Fix the thing");
    lacks(&found, "Drop it");
}

fn kind_with_a_brief(r: &Path) {
    write(r, "justfile", "check *part:\n    @true\n");
    write(
        r,
        "docs/roles/builder.md",
        "---\nname: builder\ndescription: Builds.\nmodel: sonnet\n---\n# builder\n",
    );
    write(
        r,
        "docs/workflow/kinds/feat.md",
        "---\nname: feat\ndescription: A kind.\nsteps:\n  - { role: builder, gate: just check }\nsections: [Brief]\n---\n# feat\n",
    );
}

#[test]
fn a_task_opened_from_sections_from_holds_its_kinds_sections_once_started() {
    let dir = tree();
    let r = dir.path();
    write(r, "records/tasks/README.md", "# T\n");
    kind_with_a_brief(r);
    let started = "state: claimed\nstarted: \"2026-12-21\"\n";
    task(
        r,
        "feat-1",
        &format!("opened: \"2026-12-21\"\n{started}"),
        "",
    );
    task(
        r,
        "feat-2",
        &format!("opened: \"2026-12-01\"\n{started}"),
        "",
    );
    task(r, "feat-3", "opened: \"2026-12-21\"\nstate: open\n", "");
    task(
        r,
        "feat-4",
        &format!("opened: \"2026-12-21\"\n{started}"),
        "## Brief\n\nRole: builder.\n",
    );
    let found = problems(r, "S-5");
    has(
        &found,
        "feat-1-x.md  S-5  its kind feat needs the section ## Brief once started",
    );
    for quiet in ["feat-2-x.md", "feat-3-x.md", "feat-4-x.md"] {
        lacks(&found, &format!("{quiet}  S-5  its kind"));
    }
}

fn request(root: &Path, name: &str, ids: &[&str]) {
    let sections: String = ids
        .iter()
        .map(|id| format!("## {id} · 00:07\n\n```\nwords\n## msg-20261218-99 · 01:00\n```\n\n"))
        .collect();
    let text = format!("---\ndate: \"2026-12-18\"\norder: 0\nmessages: 1\n---\n{sections}");
    write(root, &format!("records/requests/2026/12/{name}"), &text);
}

#[test]
fn a_message_id_has_its_files_day_and_a_days_counters_no_gap() {
    let dir = tree();
    let r = dir.path();
    request(
        r,
        "2026-12-18-0-day.md",
        &["msg-20261218-1", "R-20261218-2"],
    );
    assert_eq!(problems(r, "S-9"), Vec::<String>::new());
    request(
        r,
        "2026-12-18-1-x.md",
        &[
            "msg-20261218-6",
            "msg-20261218-5",
            "msg-20261218-2",
            "msg-20261217-1",
        ],
    );
    let found = problems(r, "S-9");
    has(
        &found,
        "2026-12-18-1-x.md:27  S-9  msg-20261217-1: its day is not its file's day",
    );
    has(
        &found,
        "2026-12-18-1-x.md:13  S-9  msg-20261218-5: a day's counters go up within a file",
    );
    has(
        &found,
        "2026-12-18-1-x.md:20  S-9  msg-20261218-2: used twice, also records/requests/2026/12/2026-12-18-0-day.md:13",
    );
    has(&found, "msg-20261218-3 is missing");
    has(&found, "msg-20261218-4 is missing");
    lacks(&found, "msg-20261218-99");
}

#[test]
fn a_superseded_adrs_successor_is_accepted_and_amends_it() {
    let dir = tree();
    let r = dir.path();
    write(
        r,
        "docs/adr/0001-one.md",
        "---\nid: ADR-0001\nstatus: superseded\nsuperseded_by: ADR-0002\n---\n# ADR-0001 — One\n\n- **Status:** superseded\n",
    );
    write(
        r,
        "docs/adr/0002-two.md",
        "---\nid: ADR-0002\nstatus: proposed\namends: []\n---\n# ADR-0002 — Two\n\n- **Status:** proposed\n",
    );
    let found = problems(r, "S-5");
    has(
        &found,
        "0001-one.md  S-5  its successor ADR-0002 is proposed, not accepted",
    );
    has(
        &found,
        "0001-one.md  S-5  its successor ADR-0002 does not name it in amends",
    );
}
