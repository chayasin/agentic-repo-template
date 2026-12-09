use crate::support::*;
use std::fs;

#[test]
fn a_question_is_asked_then_answered_from_the_owners_message() {
    let dir = records();
    let root = dir.path();
    let out = asked(root, "Which colour?");
    assert!(out.contains("wrote records/questions/0-999/0-99/q-1-which-colour.md"));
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

#[test]
fn an_ask_without_a_full_body_is_refused_and_nothing_is_written() {
    let dir = records();
    let root = dir.path();
    for (body, why) in [
        ("", "empty"),
        ("## Now\n\nstate\n", "## Recommendation"),
        ("## Recommendation\n\nr\n", "## Now"),
        ("## Now\n\n## Recommendation\n\nr\n", "## Now"),
    ] {
        let out = run(root, &["ask", "Why"], Some(body));
        assert!(!out.status.success(), "{body}");
        let said = text(&out.stderr);
        assert!(
            said.contains(why) || why == "empty" && said.contains("empty"),
            "{said}"
        );
        assert_eq!(subject(root), "base");
        assert_eq!(git(root, &["status", "--porcelain"]), "");
    }
}

#[test]
fn an_ask_with_a_full_body_passes_s_5_and_keeps_the_body() {
    let dir = records();
    let root = dir.path();
    asked(root, "Which colour?");
    let file = fs::read_to_string(root.join("records/questions/0-999/0-99/q-1-which-colour.md"))
        .expect("read");
    assert!(
        file.contains(&format!("# Q-1 — Which colour?\n\n{}", BODY.trim())),
        "{file}"
    );
    let checked = text(&run(root, &["check"], None).stdout);
    assert!(!checked.contains("S-5"), "{checked}");
}
