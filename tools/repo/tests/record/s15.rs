use crate::common::write;
use crate::requirements::{ledger, repo_check};
use crate::support::*;
use std::fs;

const PATH: &str = "records/requirements/report/rq-1-a-button.md";

fn file(state: &str, history: &str) -> String {
    format!(
        "---\nid: \"RQ-1\"\ntitle: \"A button\"\nstate: \"{state}\"\narea: \"report\"\n---\n# RQ-1 — A button\n\n## Now\nA button\n\n## History\n{history}\n"
    )
}

fn task(id: &str, state: &str, extra: &str) -> String {
    let done = if state == "done" {
        "done: \"2026-11-30\"\n"
    } else {
        ""
    };
    format!(
        "---\nid: \"{id}\"\nmilestone: \"M1\"\nstate: \"{state}\"\ntitle: \"T\"\nresult: \"\"\n{done}from: []\nblocked_by: []\n{extra}---\n# {id} — T\n\nx\n"
    )
}

#[test]
fn an_event_must_cite_a_real_message_and_the_header_must_follow_the_last_event() {
    let (dir, day) = ledger();
    let root = dir.path();
    let good = format!("- {} · {} · added · A button", day.date, day.message(1));
    let bad = format!(
        "- {0} · R-20200101-1 · added · A button\n- 2020-01-01 · {1} · restored · back",
        day.date,
        day.message(1)
    );
    write(root, PATH, &file("dropped", &format!("{good}\n{bad}")));
    let said = repo_check(root);
    for want in [
        "R-20200101-1 is no owner's message",
        "the date is before its request's",
        "the header says dropped, the history ends on wanted",
    ] {
        assert!(said.contains(want), "{want}\n{said}");
    }
}

const TASKS: &str = "records/tasks/d/0-999/0-99";

fn put_tasks(root: &std::path::Path) {
    let rows = [
        ("d-2-t.md", task("D-2", "open", "for: [\"RQ-1\"]\n")),
        ("d-3-t.md", task("D-3", "done", "for: [\"RQ-1\"]\n")),
        (
            "d-4-t.md",
            task("D-4", "done", "for: [\"RQ-9\"]\nundoes: [\"D-8\"]\n"),
        ),
    ];
    for (name, text) in rows {
        write(root, &format!("{TASKS}/{name}"), &text);
    }
}

#[test]
fn a_dropped_requirement_warns_on_an_open_task_and_a_done_one_with_no_undo() {
    let (dir, day) = ledger();
    let root = dir.path();
    let (a, b) = (day.message(1), day.message(2));
    let history = format!(
        "- {0} · {a} · added · A button\n- {0} · {b} · dropped · no",
        day.date
    );
    write(root, PATH, &file("dropped", &history));
    put_tasks(root);
    let said = repo_check(root);
    for want in [
        "D-2 is open for RQ-1, which is dropped; drop it",
        "RQ-1 is dropped and D-3 is done, but no task undoes it",
        "for names RQ-9, which is no requirement",
        "undoes names D-8, which is no task",
    ] {
        assert!(
            said.contains(&format!("S-15 warn  {want}")),
            "{want}\n{said}"
        );
    }
    assert!(!said.contains("  S-15  "), "{said}");
    write(
        root,
        &format!("{TASKS}/d-5-t.md"),
        &task("D-5", "open", "for: [\"RQ-1\"]\nundoes: [\"D-3\"]\n"),
    );
    let after = repo_check(root);
    assert!(
        !after.contains("D-3 is done, but no task undoes"),
        "{after}"
    );
    assert!(!after.contains("D-5 is open for RQ-1"), "{after}");
}

#[test]
fn a_history_grows_by_new_lines_only_and_a_requirement_is_not_deleted() {
    let (dir, day) = ledger();
    let root = dir.path();
    let (m1, m2) = (day.message(1), day.message(2));
    ok(root, &["want", "A button", &m1, "--area", "report"]);
    let path = &dated("records/requirements", "req-1-a-button.md");
    let mut text = fs::read_to_string(root.join(path)).expect("read");
    assert!(!repo_check(root).contains("S-15"));
    text = text.replace("· added · A button\n", "· added · A big button\n");
    fs::write(root.join(path), &text).expect("write");
    let said = repo_check(root);
    assert!(said.contains("S-15  a history only grows"), "{said}");
    git(root, &["checkout", "-q", "--", path]);
    ok(root, &["change", "RQ-1", &m2, "blue button"]);
    assert!(!repo_check(root).contains("a history only grows"));
    fs::remove_file(root.join(path)).expect("remove");
    assert!(repo_check(root).contains("S-15  a requirement's file went"));
}

#[test]
fn a_wanted_requirement_has_no_open_undo_and_a_dropped_undo_does_not_count() {
    let (dir, day) = ledger();
    let root = dir.path();
    let (a, b) = (day.message(1), day.message(2));
    let history = format!("- {0} · {a} · added · A button", day.date);
    write(root, PATH, &file("wanted", &history));
    let done = task("D-2", "done", "for: [\"RQ-1\"]\n");
    write(root, &format!("{TASKS}/d-2-t.md"), &done);
    let open = task("D-3", "open", "for: [\"RQ-1\"]\nundoes: [\"D-2\"]\n");
    write(root, &format!("{TASKS}/d-3-t.md"), &open);
    let said = repo_check(root);
    assert!(
        said.contains("D-3 undoes work, but RQ-1 is wanted"),
        "{said}"
    );
    let gone = format!("{history}\n- {0} · {b} · dropped · no", day.date);
    write(root, PATH, &file("dropped", &gone));
    let dropped = task("D-3", "dropped", "for: [\"RQ-1\"]\nundoes: [\"D-2\"]\n");
    write(root, &format!("{TASKS}/d-3-t.md"), &dropped);
    let said = repo_check(root);
    assert!(
        said.contains("RQ-1 is dropped and D-2 is done, but no task undoes it"),
        "{said}"
    );
}

fn check_from(root: &std::path::Path, base: &str) -> String {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_repo"))
        .arg("check")
        .env("REPO_BASE", base)
        .current_dir(root)
        .output()
        .expect("run");
    text(&out.stdout)
}

#[test]
fn a_committed_edit_of_a_history_or_a_request_is_found_from_repo_base() {
    let (dir, day) = ledger();
    let root = dir.path();
    ok(
        root,
        &["want", "A button", &day.message(1), "--area", "report"],
    );
    let before = git(root, &["rev-parse", "HEAD"]);
    let path = &dated("records/requirements", "req-1-a-button.md");
    let edited = read_file(root, path).replace("· added · A button\n", "· added · A big button\n");
    std::fs::write(root.join(path), edited).expect("write");
    let request = git(root, &["ls-files", "records/requests"])
        .lines()
        .find(|l| l.ends_with(".md") && !l.ends_with("README.md") && l.contains("-0-day"))
        .expect("request")
        .to_owned();
    let words = read_file(root, &request).replace("add an export button", "add a big button");
    std::fs::write(root.join(&request), words).expect("write");
    git(root, &["commit", "-qam", "edits"]);
    let plain = repo_check(root);
    assert!(!plain.contains("a history only grows"), "{plain}");
    let said = check_from(root, &before);
    assert!(said.contains("S-15  a history only grows"), "{said}");
    assert!(said.contains("S-9"), "{said}");
    let zero = check_from(root, "0000000000000000000000000000000000000000");
    assert!(!zero.contains("a history only grows"), "{zero}");
}

fn read_file(root: &std::path::Path, path: &str) -> String {
    fs::read_to_string(root.join(path)).expect("read")
}
