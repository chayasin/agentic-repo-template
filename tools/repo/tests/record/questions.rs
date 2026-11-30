use crate::support::*;
use std::fs;

#[test]
fn a_question_is_asked_then_answered_from_the_owners_message() {
    let dir = records();
    let root = dir.path();
    let out = ok(root, &["ask", "Which colour?"]);
    assert!(out.contains("wrote records/questions/0-999/0-99/q-1-which-colour.md; fill its Now"));
    assert_eq!(subject(root), "records: Q-1 asked");
    assert!(
        fails(root, &["answer", "Q-1", "R-20260101-9", "Blue", "D-1"])
            .contains("no owner's message")
    );
    let made = run(root, &["request"], Some("blue\n"));
    let request = written(&text(&made.stdout));
    let date = request.rsplit('/').next().expect("name")[..10].to_owned();
    let name = format!("R-{}-1", date.replace('-', ""));
    ok(root, &["answer", "Q-1", &name, "Blue", "D-1"]);
    assert_eq!(subject(root), "records: Q-1 answered");
    let file = fs::read_to_string(root.join("records/questions/0-999/0-99/q-1-which-colour.md"))
        .expect("read");
    assert!(file.contains("state: \"answered\"\nasked: "), "{file}");
    assert!(file.contains("\nanswered: \""), "{file}");
    let link = format!(
        "../../../requests/{}/{}/{date}-0-day.md#{}--",
        &date[..4],
        &date[5..7],
        name.to_lowercase()
    );
    assert!(
        file.contains(&format!("\n## Answer\n\nBlue ([{name}]({link}")),
        "{file}"
    );
    assert!(file.ends_with(")\n\n## Went to\n\nD-1\n"), "{file}");
    assert!(fails(root, &["answer", "Q-1", &name, "x", "y"]).contains("not open"));
}
