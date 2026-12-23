use crate::support::*;
use std::fs;

#[test]
fn a_question_is_asked_then_answered_from_the_owners_message() {
    let dir = records();
    let root = dir.path();
    let out = asked(root, "Which colour?");
    assert!(out.contains(&format!(
        "wrote {}",
        dated("records/questions", "question-1-which-colour.md")
    )));
    assert_eq!(subject(root), "records: question-1 asked");
    assert!(
        fails(
            root,
            &["answer", "question-1", "R-20260101-9", "Blue", "D-1"]
        )
        .contains("no owner's message")
    );
    let made = run(root, &["request"], Some("blue\n"));
    let request = written(&text(&made.stdout));
    let date = request.rsplit('/').next().expect("name")[..10].to_owned();
    let name = format!("msg-{}-1", date.replace('-', ""));
    ok(root, &["answer", "question-1", &name, "Blue", "D-1"]);
    assert_eq!(subject(root), "records: question-1 answered");
    let file =
        fs::read_to_string(root.join(dated("records/questions", "question-1-which-colour.md")))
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
    assert!(fails(root, &["answer", "question-1", &name, "x", "y"]).contains("not open"));
}

#[test]
fn an_answer_links_the_messages_heading_in_each_form() {
    for by in [" · hook", " · hand", ""] {
        let dir = records();
        let root = dir.path();
        asked(root, "Which colour?");
        let request = written(&text(&run(root, &["request"], Some("blue\n")).stdout));
        let old = fs::read_to_string(root.join(&request)).expect("read");
        fs::write(
            root.join(&request),
            old.replace(" · hand\n", &format!("{by}\n")),
        )
        .expect("write");
        assert!(crate::common::repo(root, &["lists"]).0);
        git(root, &["add", "-A"]);
        git(root, &["commit", "-q", "--allow-empty", "-m", "form"]);
        let body = fs::read_to_string(root.join(&request)).expect("read");
        let heading = body
            .lines()
            .find_map(|l| l.strip_prefix("## msg-"))
            .expect("heading");
        assert!(heading.ends_with(by), "{heading}");
        let id = format!("msg-{}", heading.split(' ').next().expect("id"));
        ok(root, &["answer", "question-1", &id, "Blue", "D-1"]);
        let anchor = format!(
            "#msg-{})",
            heading.replace([':', '·'], "").replace(' ', "-")
        );
        let file =
            fs::read_to_string(root.join(dated("records/questions", "question-1-which-colour.md")))
                .expect("read");
        assert!(file.contains(&anchor), "{anchor} in {file}");
        let checked = text(&run(root, &["check"], None).stdout);
        assert!(!checked.contains("no heading"), "{checked}");
    }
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
    let file =
        fs::read_to_string(root.join(dated("records/questions", "question-1-which-colour.md")))
            .expect("read");
    assert!(
        file.contains(&format!("# question-1 — Which colour?\n\n{}", BODY.trim())),
        "{file}"
    );
    let checked = text(&run(root, &["check"], None).stdout);
    assert!(!checked.contains("S-5"), "{checked}");
}
