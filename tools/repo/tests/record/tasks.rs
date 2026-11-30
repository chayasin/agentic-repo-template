use crate::support::*;
use std::fs;

#[test]
fn a_task_is_opened_and_closed_each_in_its_own_commit() {
    let dir = records();
    let root = dir.path();
    let out = ok(root, &["task", "M1", "Sketch it"]);
    let path = "records/tasks/d/0-999/0-99/d-2-sketch-it.md";
    assert!(out.starts_with(&format!("wrote {path}; write what it needs")));
    assert_eq!(subject(root), "records: D-2 opened");
    let file = fs::read_to_string(root.join(path)).expect("read");
    assert!(file.starts_with("---\nid: \"D-2\"\nmilestone: \"M1\"\nstate: \"open\"\ntitle: \"Sketch it\"\nresult: \"\"\nfrom: []\nblocked_by: []\n---\n# D-2 — Sketch it\n"));
}

#[test]
fn a_task_is_closed_with_its_date_and_result_and_the_lists_follow() {
    let dir = records();
    let root = dir.path();
    ok(root, &["done", "D-1", "the screens "]);
    assert_eq!(subject(root), "records: D-1 done");
    let closed = fs::read_to_string(root.join("records/tasks/d-1-first.md")).expect("read");
    assert!(closed.contains("state: \"done\""), "{closed}");
    assert!(!closed.contains("next:"), "{closed}");
    assert!(closed.contains("\ndone: \""), "{closed}");
    assert!(closed.contains("\n\nDone 20"), "{closed}");
    assert!(closed.ends_with(": the screens\n"), "{closed}");
    let found = files_in(&root.join("records/tasks/done"));
    let page = found.iter().find(|p| !p.ends_with("README.md"));
    let done = fs::read_to_string(page.expect("a day list")).expect("list");
    assert!(done.contains("[D-1](../../../d-1-first.md)"), "{done}");
    assert!(fails(root, &["done", "D-1", "again"]).contains("D-1 is already done"));
}

#[test]
fn a_task_with_no_milestone_no_title_letters_or_a_missing_id_is_refused() {
    let dir = records();
    let root = dir.path();
    assert!(fails(root, &["done", "D-9", "x"]).contains("no task D-9"));
    assert!(fails(root, &["task", "M9", "x"]).contains("no milestone M9"));
    assert!(fails(root, &["task", "M1", "ไหม"]).contains("at least one letter"));
    assert_eq!(git(root, &["status", "--porcelain"]), "");
}

#[test]
fn a_failing_commit_is_rolled_back_and_the_next_command_works() {
    let dir = records();
    let root = dir.path();
    let hook = root.join(".git/hooks/commit-msg");
    fs::create_dir_all(hook.parent().expect("hooks")).expect("hooks");
    fs::write(&hook, "#!/bin/sh\nexit 1\n").expect("hook");
    fs::set_permissions(&hook, std::os::unix::fs::PermissionsExt::from_mode(0o755)).expect("chmod");
    let said = fails(root, &["session", "first", "The first"]);
    assert!(said.contains("rolled back"), "{said}");
    assert_eq!(git(root, &["status", "--porcelain", "-uall"]), "");
    assert_eq!(subject(root), "base");
    fs::remove_file(&hook).expect("remove");
    ok(root, &["task", "M1", "After"]);
    assert_eq!(subject(root), "records: D-2 opened");
}
