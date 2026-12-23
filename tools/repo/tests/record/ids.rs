use crate::requirements::ledger;
use crate::support::*;
use std::fs;

fn first(root: &std::path::Path) -> String {
    fs::read_to_string(root.join("records/tasks/d/0-999/0-99/d-1-first.md")).expect("read")
}

#[test]
fn done_takes_a_word_id_and_an_alias_and_writes_the_stored_id() {
    let dir = records();
    let root = dir.path();
    ok(root, &["done", "design-1", "the screens"]);
    assert_eq!(subject(root), "records: D-1 done");
    assert!(first(root).contains("state: \"done\""));
    assert!(fails(root, &["done", "D-1", "again"]).contains("D-1 is already done"));
}

#[test]
fn a_task_found_by_its_alias_field_keeps_its_own_id() {
    let dir = records();
    let root = dir.path();
    let file = first(root).replace("id: \"D-1\"", "id: \"design-1\"\nalias: \"D-1\"");
    fs::write(root.join("records/tasks/d/0-999/0-99/d-1-first.md"), file).expect("write");
    git(root, &["commit", "-qam", "moved"]);
    ok(root, &["done", "D-1", "the screens"]);
    assert_eq!(subject(root), "records: design-1 done");
}

#[test]
fn parent_and_the_task_flags_take_either_form() {
    let dir = records();
    let root = dir.path();
    ok(root, &["task", "M1", "Second", "--parent", "design-1"]);
    let second = ok(root, &["task", "M1", "Third", "--blocked-by", "feat-2"]);
    assert!(second.starts_with("wrote "), "{second}");
    let text =
        fs::read_to_string(root.join(dated("records/tasks", "feat-3-third.md"))).expect("read");
    assert!(text.contains("feat-2"), "{text}");
    ok(root, &["parent", "design-1", "feat-3"]);
    let text =
        fs::read_to_string(root.join(dated("records/tasks", "feat-3-third.md"))).expect("read");
    assert!(text.contains("parent: \"D-1\""), "{text}");
    assert!(fails(root, &["parent", "design-1", "design-9"]).contains("no task design-9"));
}

#[test]
fn answer_takes_a_word_question_and_a_word_message() {
    let dir = records();
    let root = dir.path();
    asked(root, "Which colour?");
    let made = run(root, &["request"], Some("blue\n"));
    let request = written(&text(&made.stdout));
    let day = request.rsplit('/').next().expect("name")[..10].replace('-', "");
    ok(
        root,
        &[
            "answer",
            "question-1",
            &format!("msg-{day}-1"),
            "Blue",
            "D-1",
        ],
    );
    assert_eq!(subject(root), "records: question-1 answered");
}

#[test]
fn a_requirement_is_changed_by_its_word_id_and_the_history_keeps_the_old_message_form() {
    let (dir, day) = ledger();
    let root = dir.path();
    ok(root, &["want", "export CSV", &day.message(1)]);
    let old = day.message(2).replace("msg-", "R-");
    ok(root, &["change", "req-1", &old, "CSV and PDF"]);
    let found = files_in(&root.join("records/requirements"));
    let path = found
        .iter()
        .find(|p| p.to_string_lossy().contains("req-1-"));
    let text = fs::read_to_string(path.expect("file")).expect("read");
    assert!(
        text.contains(&day.message(2)) && !text.contains("R-"),
        "{text}"
    );
}

#[test]
fn a_question_a_requirement_and_a_message_are_written_as_words() {
    let (dir, day) = ledger();
    let root = dir.path();
    assert!(day.message(1).starts_with("msg-"));
    ok(root, &["want", "export CSV", &day.message(1)]);
    assert_eq!(subject(root), "records: req-1 wanted");
    asked(root, "Which colour?");
    assert_eq!(subject(root), "records: question-1 asked");
    let found = files_in(&root.join("records/requests"));
    let body = fs::read_to_string(&found[0]).expect("read");
    assert!(
        body.contains("## msg-") && !body.contains("## R-"),
        "{body}"
    );
}
