mod common;

use common::{repo, tree, write};

fn records_output() -> String {
    let dir = tree();
    let root = dir.path();
    write(
        root,
        "docs/adr/README.md",
        "# ADRs\n\n- [0001-one.md](0001-one.md)\n",
    );
    write(
        root,
        "docs/adr/0001-one.md",
        "---\nid: ADR-0001\nstatus: accepted\nsuperseded_by: ADR-0009\n---\n# ADR-0001 — One\n\n- **Status:** proposed\n",
    );
    write(root, "records/questions/README.md", "# Q\n");
    write(
        root,
        "records/questions/q-1-x.md",
        "---\nid: Q-2\ntitle: X\nstate: open\n---\n# Q-2 — X\n",
    );
    write(root, "records/tasks/README.md", "# T\n");
    write(
        root,
        "records/tasks/d/0-999/0-99/d-1-x.md",
        "---\nid: \"D-1\"\nmilestone: M9\nstate: blocked\ntitle: X\n---\n# D-1 — X\n",
    );
    write(root, "records/sessions/README.md", "# S\n");
    write(
        root,
        "records/sessions/2026/11/2026-11-30-1-a.md",
        "---\ndate: 2026-11-29\norder: 0\ntitle: A\n---\n# A\n",
    );
    repo(root, &["check"]).1
}

#[test]
fn adr_question_task_and_session_headers_are_checked() {
    let text = records_output();
    for want in [
        "docs/adr/0001-one.md  S-5  the header says accepted, the status line says proposed",
        "docs/adr/0001-one.md  S-5  names ADR-0009, which is no ADR",
        "docs/adr/0001-one.md  S-5  superseded and superseded_by go together",
        "records/questions/q-1-x.md  S-5  the id Q-2 does not match the file name",
        "records/questions/q-1-x.md  S-5  an open question needs ## Now and ## Recommendation",
        "records/tasks/d/0-999/0-99/d-1-x.md  S-5  the milestone M9 is not in the settings",
        "records/tasks/d/0-999/0-99/d-1-x.md  S-5  a blocked task names what blocks it in blocked_by",
        "2026-11-30-1-a.md  S-5  the date 2026-11-29 does not match the file name",
        "S-5  order is its place in the day, from 1",
        "S-5  the latest session needs ## Now; status.md takes it from there",
    ] {
        assert!(text.contains(want), "{want}\n{text}");
    }
}

#[cfg(unix)]
#[test]
fn a_record_is_taken_from_the_index_and_not_read_again() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tree();
    let root = dir.path();
    write(root, "records/tasks/README.md", "# T\n");
    write(
        root,
        "records/tasks/d/0-999/0-99/d-1-x.md",
        "---\nid: \"D-1\"\nmilestone: M9\nstate: open\ntitle: X\n---\n# D-1 — X\n",
    );
    let first = repo(root, &["check"]).1;
    let want = "records/tasks/d/0-999/0-99/d-1-x.md  S-5  the milestone M9 is not in the settings";
    assert!(first.contains(want), "{first}");
    let file = root.join("records/tasks/d/0-999/0-99/d-1-x.md");
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o000)).expect("chmod");
    let second = repo(root, &["check"]).1;
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).expect("chmod");
    assert!(second.contains(want), "{second}");
}

#[test]
fn a_record_longer_than_the_limit_is_found_from_its_line_count() {
    let dir = tree();
    let root = dir.path();
    write(root, "records/tasks/README.md", "# T\n");
    let long = "line\n".repeat(160);
    write(
        root,
        "records/tasks/d/0-999/0-99/d-1-x.md",
        &format!("---\nid: \"D-1\"\nmilestone: M1\nstate: open\ntitle: X\n---\n# D-1 — X\n{long}"),
    );
    let text = repo(root, &["check"]).1;
    assert!(
        text.contains("records/tasks/d/0-999/0-99/d-1-x.md  S-4  167 lines, over the limit of 150"),
        "{text}"
    );
}

#[test]
fn a_titled_link_to_a_superseded_doc_is_found_in_a_record() {
    let dir = tree();
    let root = dir.path();
    write(
        root,
        "docs/adr/README.md",
        "# A\n\n- [0001-one.md](0001-one.md)\n",
    );
    write(
        root,
        "docs/adr/0001-one.md",
        "---\nid: ADR-0001\nstatus: superseded\nsuperseded_by: ADR-0001\n---\n# ADR-0001 — One\n\n*Status: superseded.*\n",
    );
    write(root, "records/tasks/README.md", "# T\n");
    write(
        root,
        "records/tasks/d/0-999/0-99/d-1-x.md",
        "---\nid: \"D-1\"\nmilestone: M1\nstate: open\ntitle: X\n---\n# D-1 — X\n\nSee [old](../../../../../docs/adr/0001-one.md \"t\").\n",
    );
    let text = repo(root, &["check"]).1;
    assert!(
        text.contains(
            "records/tasks/d/0-999/0-99/d-1-x.md:9  S-11  links docs/adr/0001-one.md, which is superseded"
        ),
        "{text}"
    );
}

#[test]
fn a_non_markdown_file_in_a_record_folder_gets_no_length_check() {
    let dir = tree();
    let root = dir.path();
    write(root, "records/tasks/README.md", "# T\n");
    write(
        root,
        "records/tasks/d/0-999/0-99/d-1-x.json",
        &"{}\n".repeat(200),
    );
    let text = repo(root, &["check"]).1;
    assert!(!text.contains("d-1-x.json  S-4"), "{text}");
}

#[test]
fn a_task_that_is_not_done_may_link_a_path_that_does_not_exist_yet() {
    let dir = tree();
    let root = dir.path();
    write(root, "records/tasks/README.md", "# T\n");
    let task = |state: &str| {
        format!(
            "---\nid: \"D-1\"\nmilestone: M1\nstate: {state}\ntitle: X\n---\n# D-1 — X\n\nThe result goes to [the folder](../../../../../docs/later/README.md) and [a heading](../../../../../docs/guide.md#nope).\n"
        )
    };
    let link = "records/tasks/d/0-999/0-99/d-1-x.md:9  S-6  no file docs/later/README.md";
    for state in ["open", "claimed"] {
        write(root, "records/tasks/d/0-999/0-99/d-1-x.md", &task(state));
        let text = repo(root, &["check"]).1;
        assert!(!text.contains(link), "{state}\n{text}");
        assert!(
            text.contains(
                "records/tasks/d/0-999/0-99/d-1-x.md:9  S-6  no heading #nope in docs/guide.md"
            ),
            "{text}"
        );
    }
    write(root, "records/tasks/d/0-999/0-99/d-1-x.md", &task("done"));
    let text = repo(root, &["check"]).1;
    assert!(text.contains(link), "{text}");
}
