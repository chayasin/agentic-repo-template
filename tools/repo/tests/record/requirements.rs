use crate::common::write;
use crate::support::*;
use std::fs;
use std::path::Path;

pub struct Day {
    pub date: String,
}

impl Day {
    pub fn message(&self, k: u32) -> String {
        format!("R-{}-{k}", self.date.replace('-', ""))
    }
}

pub fn ledger() -> (tempfile::TempDir, Day) {
    let dir = records();
    let root = dir.path();
    write(
        root,
        "records/requirements/README.md",
        "# Requirements\n\nIntro.\n",
    );
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "requirements"]);
    let mut date = String::new();
    for words in [
        "add an export button",
        "delete this button",
        "bring it back, CSV only",
    ] {
        let made = run(root, &["request"], Some(words));
        let name = written(&text(&made.stdout));
        date = name.rsplit('/').next().expect("name")[..10].to_owned();
    }
    (dir, Day { date })
}

fn read(root: &Path, path: &str) -> String {
    fs::read_to_string(root.join(path)).expect("read")
}

const REPORT: &str = "records/requirements/report/rq-1-an-export-button-on-the-report.md";
const BUTTON: &str = "An export button on the report";

#[test]
fn a_requirement_is_wanted_with_its_history_and_its_lists() {
    let (dir, day) = ledger();
    let root = dir.path();
    let m1 = day.message(1);
    let out = ok(root, &["want", BUTTON, &m1, "--area", "report"]);
    assert!(out.contains(&format!("wrote {REPORT}")), "{out}");
    assert_eq!(subject(root), "records: RQ-1 wanted");
    let want = format!(
        "---\nid: \"RQ-1\"\ntitle: \"{BUTTON}\"\nstate: \"wanted\"\narea: \"report\"\n---\n# RQ-1 — {BUTTON}\n\n## Now\n{BUTTON}\n\n## History\n- {} · {m1} · added · {BUTTON}\n",
        day.date
    );
    assert_eq!(read(root, REPORT), want);
    let area = read(root, "records/requirements/report/README.md");
    assert!(
        area.contains(&format!(
            "[RQ-1](rq-1-an-export-button-on-the-report.md) wanted — {BUTTON}"
        )),
        "{area}"
    );
    let top = read(root, "records/requirements/README.md");
    assert!(
        top.contains("[report/](report/README.md): 1 wanted, 0 met, 0 dropped"),
        "{top}"
    );
    assert!(fails(root, &["want", "x", "R-20200101-1"]).contains("no owner's message"));
    assert!(fails(root, &["want", "x", &m1, "--area", "Bad Area"]).contains("kebab"));
    assert_eq!(git(root, &["status", "--porcelain"]), "");
}

fn built(root: &Path, day: &Day) -> String {
    ok(root, &["want", BUTTON, &day.message(1), "--area", "report"]);
    ok(
        root,
        &["task", "M1", "Build the export button", "--for", "RQ-1"],
    );
    let task = "records/tasks/d/0-999/0-99/d-2-build-the-export-button.md";
    assert!(read(root, task).contains("blocked_by: []\nfor: [\"RQ-1\"]\n---\n"));
    assert!(fails(root, &["task", "M1", "x", "--for", "RQ-9"]).contains("no requirement RQ-9"));
    let message = "D-2 Build the export button\n\nTask: D-2";
    git(root, &["commit", "-q", "--allow-empty", "-m", message]);
    git(root, &["log", "-1", "--format=%h"])
}

#[test]
fn the_last_task_done_makes_the_requirement_met() {
    let (dir, day) = ledger();
    let root = dir.path();
    built(root, &day);
    ok(root, &["done", "D-2", "built"]);
    let met = read(root, REPORT);
    assert!(met.contains("state: \"met\""));
    let line = format!(
        "{} · {} · met · D-2 done; every task for it done",
        day.date,
        day.message(1)
    );
    assert!(met.contains(&line), "{met}");
    let story = ok(root, &["req", "RQ-1"]);
    assert_eq!(story.matches("the owner:").count(), 1, "{story}");
    assert!(
        story.contains("met  D-2 done; every task for it done"),
        "{story}"
    );
}

#[test]
fn a_dropped_requirement_opens_an_undo_task_naming_the_commit() {
    let (dir, day) = ledger();
    let root = dir.path();
    let commit = built(root, &day);
    ok(root, &["done", "D-2", "built"]);
    let out = ok(
        root,
        &["drop", "RQ-1", &day.message(2), "delete this button"],
    );
    assert!(out.contains("opened D-3 Undo D-2"), "{out}");
    assert_eq!(subject(root), "records: RQ-1 dropped");
    let undo = read(root, "records/tasks/d/0-999/0-99/d-3-undo-d-2.md");
    assert!(
        undo.contains("for: [\"RQ-1\"]\nundoes: [\"D-2\"]\n"),
        "{undo}"
    );
    assert!(undo.contains(&commit), "{undo}");
    let dropped = read(root, REPORT);
    assert!(dropped.contains("state: \"dropped\""));
    assert!(dropped.contains("## Now\nDropped: delete this button\n"));
    assert!(fails(root, &["drop", "RQ-1", &day.message(2), "again"]).contains("already dropped"));
}

#[test]
fn a_dropped_requirement_comes_back_and_the_check_stays_clean() {
    let (dir, day) = ledger();
    let root = dir.path();
    built(root, &day);
    ok(root, &["done", "D-2", "built"]);
    ok(
        root,
        &["drop", "RQ-1", &day.message(2), "delete this button"],
    );
    let m3 = day.message(3);
    ok(root, &["change", "RQ-1", &m3, "back, CSV only"]);
    assert_eq!(subject(root), "records: RQ-1 restored");
    let undo = read(root, "records/tasks/d/0-999/0-99/d-3-undo-d-2.md");
    assert!(undo.contains("state: \"dropped\""), "{undo}");
    let back = read(root, REPORT);
    assert!(back.contains("state: \"wanted\""));
    assert!(back.contains("## Now\nback, CSV only\n"));
    let last = format!("{} · {m3} · restored · back, CSV only\n", day.date);
    assert!(back.ends_with(&last), "{back}");
    assert!(!repo_check(root).contains("S-15"));
}

pub fn repo_check(root: &Path) -> String {
    let out = run(root, &["check"], None);
    text(&out.stdout)
}

#[test]
fn dropping_a_requirement_drops_its_open_tasks_and_changing_one_that_stands_is_changed() {
    let (dir, day) = ledger();
    let root = dir.path();
    let (m1, m2) = (day.message(1), day.message(2));
    ok(root, &["want", "Dark mode", &m1]);
    ok(root, &["task", "M1", "Dark theme", "--for", "RQ-1"]);
    ok(root, &["change", "RQ-1", &m2, "dark mode, auto"]);
    assert!(
        read(root, "records/requirements/general/rq-1-dark-mode.md")
            .contains("· changed · dark mode, auto")
    );
    let out = ok(root, &["drop", "RQ-1", &m2, "no dark mode"]);
    assert!(out.contains("dropped D-2"), "{out}");
    let task = read(root, "records/tasks/d/0-999/0-99/d-2-dark-theme.md");
    assert!(
        task.contains("state: \"dropped\"") && task.contains("\ndone: \""),
        "{task}"
    );
    assert!(!repo_check(root).contains("S-15"));
}

#[test]
fn the_index_answers_req_and_reqs_with_the_owners_words() {
    let (dir, day) = ledger();
    let root = dir.path();
    let m1 = day.message(1);
    ok(root, &["want", BUTTON, &m1, "--area", "report"]);
    ok(root, &["task", "M1", "Build it", "--for", "RQ-1"]);
    let listed = ok(root, &["reqs"]);
    assert!(
        listed.contains(&format!("RQ-1  wanted  report  {BUTTON}")),
        "{listed}"
    );
    assert!(ok(root, &["reqs", "--state", "dropped"]).is_empty());
    assert!(ok(root, &["reqs", "--area", "report"]).contains("RQ-1"));
    let story = ok(root, &["req", "RQ-1"]);
    assert!(story.contains("the owner: add an export button"), "{story}");
    assert!(story.contains("D-2  open  Build it"), "{story}");
    let rows = ok(
        root,
        &["sql", "select kind, request from requirement_events"],
    );
    assert!(
        rows.contains(&format!("\"kind\":\"added\",\"request\":\"{m1}\"")),
        "{rows}"
    );
    assert!(fails(root, &["req", "RQ-9"]).contains("no requirement RQ-9"));
}

fn put(root: &Path, n: u32, day: &Day) {
    let text = format!(
        "---\nid: \"RQ-{n}\"\ntitle: \"T {n}\"\nstate: \"wanted\"\narea: \"big\"\n---\n# RQ-{n} — T {n}\n\n## Now\nx\n\n## History\n- {} · {} · added · x\n",
        day.date,
        day.message(1)
    );
    write(
        root,
        &format!("records/requirements/big/rq-{n}-t.md"),
        &text,
    );
}

#[test]
fn a_long_area_list_is_paged_and_comes_back_when_it_shrinks() {
    let (dir, day) = ledger();
    let root = dir.path();
    for n in 1..=170 {
        put(root, n, &day);
    }
    ok(root, &["lists"]);
    let index = read(root, "records/requirements/big/README.md");
    assert!(index.contains("[list, page 1](rq-1.md)"), "{index}");
    assert!(index.lines().count() < 20, "{index}");
    let page = read(root, "records/requirements/big/rq-1.md");
    assert!(
        page.lines().count() <= 150 && page.contains("](README.md)"),
        "{page}"
    );
    assert!(
        read(root, "records/requirements/README.md").contains("[big/](big/README.md): 170 wanted")
    );
    for n in 31..=170 {
        fs::remove_file(root.join(format!("records/requirements/big/rq-{n}-t.md"))).expect("rm");
    }
    ok(root, &["lists"]);
    assert!(!root.join("records/requirements/big/rq-1.md").exists());
    assert!(read(root, "records/requirements/big/README.md").contains("[RQ-30](rq-30-t.md)"));
}
