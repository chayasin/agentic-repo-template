use crate::common::write;
use crate::support::*;
use std::fs;
use std::path::Path;

fn commit(root: &Path) {
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "more"]);
}

#[test]
fn a_question_asked_after_an_answered_page_exists_continues_the_numbers() {
    let dir = records();
    let root = dir.path();
    asked(root, "First?");
    let made = run(root, &["request"], Some("yes\n"));
    let request = written(&text(&made.stdout));
    let body = fs::read_to_string(root.join(&request)).expect("request");
    assert!(body.contains(" · hand\n"), "{body}");
    let date = request.rsplit('/').next().expect("n")[..10].to_owned();
    let id = format!("R-{}-1", date.replace('-', ""));
    ok(root, &["answer", "question-1", &id, "Yes", "D-1"]);
    let pages = crate::support::files_in(&root.join("records/questions"));
    assert!(
        pages
            .iter()
            .any(|p| p.to_string_lossy().contains("answered-"))
    );
    let out = asked(root, "Second?");
    assert!(out.contains("question-2-second.md"), "{out}");
}

#[test]
fn requests_and_sessions_in_a_day_folder_are_listed_found_and_mapped() {
    let dir = records();
    let root = dir.path();
    let settings = fs::read_to_string(root.join("docs/conventions/settings.yaml")).expect("s");
    write(
        root,
        "docs/conventions/settings.yaml",
        &settings.replace("maxEntries: 200", "maxEntries: 2"),
    );
    commit(root);
    asked(root, "Which?");
    let session = written(&ok(root, &["session", "day", "A day"]));
    let made = run(root, &["request"], Some("blue\n"));
    let request = written(&text(&made.stdout));
    for path in [&session, &request] {
        assert_eq!(path.matches('/').count(), 5, "{path}");
        let (day, _) = path.rsplit_once('/').expect("day");
        assert!(root.join(day).join("README.md").exists(), "{day}");
        let (month, name) = path
            .rsplit_once('/')
            .map(|(d, n)| (d.rsplit_once('/').expect("m").0, n))
            .expect("p");
        let list = fs::read_to_string(root.join(month).join("README.md")).expect("month");
        let link = path
            .rsplit('/')
            .nth(1)
            .map(|d| format!("[{d}/{name}]({d}/{name})"))
            .expect("l");
        assert!(list.contains(&link), "{list}");
    }
    let date = request.rsplit('/').next().expect("n")[..10].to_owned();
    let id = format!("R-{}-1", date.replace('-', ""));
    ok(root, &["answer", "question-1", &id, "Blue", "D-1"]);
}
