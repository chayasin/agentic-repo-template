use crate::common::write;
use crate::support::*;
use std::fs;
use std::path::Path;

pub struct Day {
    pub date: String,
}

impl Day {
    pub fn message(&self, k: u32) -> String {
        format!("msg-{}-{k}", self.date.replace('-', ""))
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

fn report() -> String {
    dated(
        "records/requirements",
        "req-1-an-export-button-on-the-report.md",
    )
}
fn top_has(root: &Path, line: &str) -> bool {
    read(root, "records/requirements/README.md").contains(line)
}

const BUTTON: &str = "An export button on the report";

#[test]
fn a_requirement_is_wanted_with_its_history_and_its_lists() {
    let (dir, day) = ledger();
    let root = dir.path();
    let m1 = day.message(1);
    let out = ok(root, &["want", BUTTON, &m1, "--area", "report"]);
    assert!(out.contains(&format!("wrote {}", report())), "{out}");
    assert_eq!(subject(root), "records: req-1 wanted");
    let want = format!(
        "---\nid: \"req-1\"\ntitle: \"{BUTTON}\"\nstate: \"wanted\"\narea: \"report\"\n---\n# req-1 — {BUTTON}\n\n## Now\n{BUTTON}\n\n## History\n- {} · {m1} · added · {BUTTON}\n",
        day.date
    );
    assert_eq!(read(root, &report()), want);
    assert!(fails(root, &["want", "x", "R-20200101-1"]).contains("no owner's message"));
    assert!(fails(root, &["want", "x", &m1, "--area", "Bad Area"]).contains("kebab"));
    assert_eq!(git(root, &["status", "--porcelain"]), "");
}

#[test]
fn the_lists_have_a_page_per_area_and_a_calendar_of_files() {
    let (dir, day) = ledger();
    let root = dir.path();
    ok(root, &["want", BUTTON, &day.message(1), "--area", "report"]);
    let area = read(root, "records/requirements/report.md");
    let link = report().replace("records/requirements/", "");
    assert!(
        area.contains(&format!("[req-1]({link}) wanted — {BUTTON}")),
        "{area}"
    );
    assert!(!root.join("records/requirements/report").exists());
    let year = &day.date[..4];
    assert!(top_has(
        root,
        &format!("[{year}]({year}/README.md): 1 requirement")
    ));
    let month = read(
        root,
        &format!("records/requirements/{year}/{}/README.md", &day.date[5..7]),
    );
    assert!(
        month.contains("1 requirement |") && month.contains("req-1 wanted"),
        "{month}"
    );
    let top = read(root, "records/requirements/README.md");
    assert!(
        top.contains("[report](report.md): 1 wanted, 0 met, 0 dropped"),
        "{top}"
    );
}

fn built(root: &Path, day: &Day) -> String {
    ok(root, &["want", BUTTON, &day.message(1), "--area", "report"]);
    ok(
        root,
        &["task", "M1", "Build the export button", "--for", "req-1"],
    );
    let task = &dated("records/tasks", "feat-2-build-the-export-button.md");
    assert!(read(root, task).contains("blocked_by: []\nfor: [\"req-1\"]\nopened: \"20"));
    assert!(fails(root, &["task", "M1", "x", "--for", "req-9"]).contains("no requirement req-9"));
    let message = "feat-2 Build the export button\n\nTask: feat-2";
    git(root, &["commit", "-q", "--allow-empty", "-m", message]);
    git(root, &["log", "-1", "--format=%h"])
}

#[test]
fn the_last_task_done_makes_the_requirement_met() {
    let (dir, day) = ledger();
    let root = dir.path();
    built(root, &day);
    ok(root, &["done", "feat-2", "built"]);
    let met = read(root, &report());
    assert!(met.contains("state: \"met\""));
    let line = format!(
        "{} · {} · met · feat-2 done; every task for it done",
        day.date,
        day.message(1)
    );
    assert!(met.contains(&line), "{met}");
    let story = ok(root, &["req", "req-1"]);
    assert_eq!(story.matches("the owner:").count(), 1, "{story}");
    assert!(
        story.contains("met  feat-2 done; every task for it done"),
        "{story}"
    );
}

#[test]
fn a_dropped_requirement_opens_an_undo_task_naming_the_commit() {
    let (dir, day) = ledger();
    let root = dir.path();
    let commit = built(root, &day);
    ok(root, &["done", "feat-2", "built"]);
    let out = ok(
        root,
        &["drop", "req-1", &day.message(2), "delete this button"],
    );
    assert!(out.contains("opened feat-3 Undo feat-2"), "{out}");
    assert_eq!(subject(root), "records: req-1 dropped");
    let undo = read(root, &dated("records/tasks", "feat-3-undo-feat-2.md"));
    assert!(
        undo.contains("for: [\"req-1\"]\nundoes: [\"feat-2\"]\n"),
        "{undo}"
    );
    assert!(undo.contains(&commit), "{undo}");
    let dropped = read(root, &report());
    assert!(dropped.contains("state: \"dropped\""));
    assert!(dropped.contains("## Now\nDropped: delete this button\n"));
    assert!(fails(root, &["drop", "req-1", &day.message(2), "again"]).contains("already dropped"));
}

#[test]
fn a_dropped_requirement_comes_back_and_the_check_stays_clean() {
    let (dir, day) = ledger();
    let root = dir.path();
    built(root, &day);
    ok(root, &["done", "feat-2", "built"]);
    ok(
        root,
        &["drop", "req-1", &day.message(2), "delete this button"],
    );
    let m3 = day.message(3);
    ok(root, &["change", "req-1", &m3, "back, CSV only"]);
    assert_eq!(subject(root), "records: req-1 restored");
    let undo = read(root, &dated("records/tasks", "feat-3-undo-feat-2.md"));
    assert!(undo.contains("state: \"dropped\""), "{undo}");
    let back = read(root, &report());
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
    ok(root, &["task", "M1", "Dark theme", "--for", "req-1"]);
    ok(root, &["change", "req-1", &m2, "dark mode, auto"]);
    assert!(
        read(root, &dated("records/requirements", "req-1-dark-mode.md"))
            .contains("· changed · dark mode, auto")
    );
    let out = ok(root, &["drop", "req-1", &m2, "no dark mode"]);
    assert!(out.contains("dropped feat-2"), "{out}");
    let task = read(root, &dated("records/tasks", "feat-2-dark-theme.md"));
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
    ok(root, &["task", "M1", "Build it", "--for", "req-1"]);
    let listed = ok(root, &["reqs"]);
    assert!(
        listed.contains(&format!("req-1  wanted  report  {BUTTON}")),
        "{listed}"
    );
    assert!(ok(root, &["reqs", "--state", "dropped"]).is_empty());
    assert!(ok(root, &["reqs", "--area", "report"]).contains("req-1"));
    let story = ok(root, &["req", "req-1"]);
    assert!(story.contains("the owner: add an export button"), "{story}");
    assert!(story.contains("feat-2  open  Build it"), "{story}");
    let rows = ok(
        root,
        &[
            "sql",
            "select kind, request from requirement_events",
            "--json",
        ],
    );
    assert!(
        rows.contains(&format!("\"kind\":\"added\",\"request\":\"{m1}\"")),
        "{rows}"
    );
    assert!(fails(root, &["req", "req-9"]).contains("no requirement req-9"));
}

fn put(root: &Path, n: u32, day: &Day) {
    let text = format!(
        "---\nid: \"RQ-{n}\"\ntitle: \"T {n}\"\nstate: \"wanted\"\narea: \"big\"\n---\n# RQ-{n} — T {n}\n\n## Now\nx\n\n## History\n- {} · {} · added · x\n",
        day.date,
        day.message(1)
    );
    write(
        root,
        &dated("records/requirements", &format!("rq-{n}-t.md")),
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
    let index = read(root, "records/requirements/big.md");
    assert!(index.contains("[list, page 1](big-list-1.md)"), "{index}");
    assert!(index.lines().count() < 20, "{index}");
    let page = read(root, "records/requirements/big-list-1.md");
    assert!(
        page.lines().count() <= 150 && page.contains("](big.md)"),
        "{page}"
    );
    assert!(read(root, "records/requirements/README.md").contains("[big](big.md): 170 wanted"));
    for n in 31..=170 {
        let path = dated("records/requirements", &format!("rq-{n}-t.md"));
        fs::remove_file(root.join(path)).expect("rm");
    }
    ok(root, &["lists"]);
    assert!(!root.join("records/requirements/big-list-1.md").exists());
    let link = dated("", "rq-30-t.md");
    let link = link.trim_start_matches('/');
    assert!(read(root, "records/requirements/big.md").contains(&format!("[RQ-30]({link})")));
}

#[test]
fn a_requirement_filed_under_another_month_than_its_first_event_fails_s3() {
    let (dir, day) = ledger();
    let root = dir.path();
    ok(root, &["want", BUTTON, &day.message(1), "--area", "report"]);
    let at = report();
    let wrong = at.replace(&format!("{}/", &day.date[..4]), "2019/");
    fs::create_dir_all(root.join(&wrong).parent().expect("parent")).expect("mk");
    fs::rename(root.join(&at), root.join(&wrong)).expect("mv");
    let said = repo_check(root);
    assert!(said.contains("S-3  filed by the day it opened"), "{said}");
}

#[test]
fn an_area_shaped_like_a_record_file_or_a_list_page_is_refused() {
    let (dir, day) = ledger();
    let root = dir.path();
    let m1 = day.message(1);
    for bad in [
        "req-9-x",
        "readme",
        "rq-by-area",
        "rq-by-date",
        "report-list-2",
    ] {
        let said = fails(root, &["want", "x", &m1, "--area", bad]);
        assert!(said.contains("shaped like"), "{bad}: {said}");
    }
    assert!(fails(root, &["want", "x", &m1, "--area", "README"]).contains("kebab"));
    assert_eq!(git(root, &["status", "--porcelain"]), "");
}

#[test]
fn a_hand_written_area_of_a_bad_name_fails_s5() {
    let (dir, day) = ledger();
    let root = dir.path();
    ok(root, &["want", BUTTON, &day.message(1), "--area", "report"]);
    let at = report();
    let text = read(root, &at).replace("area: \"report\"", "area: \"rq-by-area\"");
    fs::write(root.join(&at), text).expect("write");
    let said = repo_check(root);
    assert!(
        said.contains("S-5  the area rq-by-area is shaped like"),
        "{said}"
    );
}

#[test]
fn an_area_folder_not_yet_moved_stays_mapped_and_wanting_goes_on() {
    let (dir, day) = ledger();
    let root = dir.path();
    put(root, 1, &day);
    let old = "records/requirements/old/rq-7-t.md";
    let text = read(root, &dated("records/requirements", "rq-1-t.md")).replace("RQ-1", "RQ-7");
    write(root, old, &text);
    write(
        root,
        "records/requirements/old/README.md",
        "# Old\n\n- [RQ-7](rq-7-t.md)\n",
    );
    ok(root, &["lists"]);
    let top = read(root, "records/requirements/README.md");
    assert!(top.contains("[old/](old/README.md)"), "{top}");
    let said = repo_check(root);
    assert!(!said.contains("records/requirements/old"), "{said}");
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "legacy"]);
    ok(root, &["want", "More", &day.message(1), "--area", "report"]);
}
