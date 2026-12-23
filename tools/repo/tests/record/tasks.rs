use crate::support::*;
use std::fs;

#[test]
fn a_task_is_opened_and_closed_each_in_its_own_commit() {
    let dir = records();
    let root = dir.path();
    let out = ok(root, &["task", "M1", "Sketch it"]);
    let path = &dated("records/tasks", "feat-2-sketch-it.md");
    assert!(out.starts_with(&format!("wrote {path}; write what it needs")));
    assert_eq!(subject(root), "records: feat-2 opened");
    let file = fs::read_to_string(root.join(path)).expect("read");
    let head = "---\nid: \"feat-2\"\nkind: \"feat\"\nmilestone: \"M1\"\nstate: \"open\"\ntitle: \"Sketch it\"\nresult: \"\"\nfrom: []\nblocked_by: []\nopened: \"20";
    assert!(file.starts_with(head), "{file}");
    assert!(file.contains("\"\n---\n# feat-2 — Sketch it\n"), "{file}");
}

#[test]
fn a_task_is_closed_with_its_date_and_result_and_the_lists_follow() {
    let dir = records();
    let root = dir.path();
    ok(root, &["done", "D-1", "the screens "]);
    assert_eq!(subject(root), "records: D-1 done");
    let closed =
        fs::read_to_string(root.join("records/tasks/d/0-999/0-99/d-1-first.md")).expect("read");
    assert!(closed.contains("state: \"done\""), "{closed}");
    assert!(!closed.contains("next:"), "{closed}");
    assert!(closed.contains("\ndone: \""), "{closed}");
    assert!(closed.contains("\n\nDone 20"), "{closed}");
    assert!(closed.ends_with(": the screens\n"), "{closed}");
    let found = files_in(&root.join("records/tasks/done"));
    let page = found.iter().find(|p| !p.ends_with("README.md"));
    let done = fs::read_to_string(page.expect("a day list")).expect("list");
    assert!(
        done.contains("[D-1](../../../d/0-999/0-99/d-1-first.md)"),
        "{done}"
    );
    assert!(fails(root, &["done", "D-1", "again"]).contains("D-1 is already done"));
}

#[test]
fn a_task_with_no_milestone_no_title_letters_or_a_missing_id_is_refused() {
    let dir = records();
    let root = dir.path();
    assert!(fails(root, &["done", "feat-9", "x"]).contains("no task feat-9"));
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
    assert_eq!(subject(root), "records: feat-2 opened");
}

fn add_file(root: &std::path::Path, path: &str) {
    crate::common::write(root, path, "x\n");
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "file"]);
}

#[test]
fn a_task_takes_its_parent_and_every_blocker() {
    let dir = records();
    let root = dir.path();
    ok(
        root,
        &[
            "task",
            "M1",
            "Second",
            "--parent",
            "D-1",
            "--blocked-by",
            "D-1",
        ],
    );
    let file =
        fs::read_to_string(root.join(dated("records/tasks", "feat-2-second.md"))).expect("read");
    assert!(
        file.contains("blocked_by: [\"D-1\"]")
            || file.contains("blocked_by:\n- D-1")
            || file.contains("blocked_by:\n- \"D-1\""),
        "{file}"
    );
    assert!(file.contains("parent: \"D-1\""), "{file}");
    ok(
        root,
        &[
            "task",
            "M1",
            "Third",
            "--blocked-by",
            "D-1",
            "--blocked-by",
            "feat-2",
        ],
    );
    let third =
        fs::read_to_string(root.join(dated("records/tasks", "feat-3-third.md"))).expect("read");
    assert!(third.contains("D-1") && third.contains("feat-2"), "{third}");
}

#[test]
fn an_unknown_parent_blocker_or_flag_is_refused_and_nothing_is_written() {
    let dir = records();
    let root = dir.path();
    assert!(fails(root, &["task", "M1", "x", "--parent", "feat-9"]).contains("no task feat-9"));
    assert!(fails(root, &["task", "M1", "x", "--blocked-by", "feat-9"]).contains("no task feat-9"));
    assert!(fails(root, &["task", "M1", "x", "--colour", "red"]).contains("unknown flag --colour"));
    assert!(fails(root, &["task", "M1", "x", "--parent"]).contains("needs a value"));
    assert!(fails(root, &["want", "x", "R-1", "--for", "RQ-1"]).contains("unknown flag --for"));
    assert!(fails(root, &["done", "D-1", "r", "--force"]).contains("unknown flag --force"));
    assert!(fails(root, &["reqs", "--colour", "x"]).contains("unknown flag --colour"));
    assert_eq!(git(root, &["status", "--porcelain"]), "");
    assert_eq!(subject(root), "base");
}

#[test]
fn every_existing_path_after_the_semicolon_is_recorded_and_a_missing_one_is_reported() {
    let dir = records();
    let root = dir.path();
    add_file(root, "docs/one.md");
    add_file(root, "tools/repo/tests/a.md");
    let said = ok(
        root,
        &[
            "done",
            "D-1",
            "Made it; docs/one.md, docs/gone.md, tools/repo/tests/ (abc1234)",
        ],
    );
    assert!(
        said.contains("not recorded in result: docs/gone.md (missing on main)"),
        "{said}"
    );
    let closed =
        fs::read_to_string(root.join("records/tasks/d/0-999/0-99/d-1-first.md")).expect("read");
    assert!(closed.contains("docs/one.md"), "{closed}");
    assert!(closed.contains("tools/repo/tests/"), "{closed}");
    let header = closed.split("---").nth(1).expect("header");
    assert!(!header.contains("gone.md"), "{header}");
}

#[test]
fn a_result_with_no_paths_leaves_the_result_empty() {
    let dir = records();
    let root = dir.path();
    let said = ok(root, &["done", "D-1", "Nothing to point at"]);
    assert!(!said.contains("missing"), "{said}");
    let closed =
        fs::read_to_string(root.join("records/tasks/d/0-999/0-99/d-1-first.md")).expect("read");
    assert!(closed.contains("result: \"\""), "{closed}");
}

fn header_of(root: &std::path::Path) -> String {
    let closed =
        fs::read_to_string(root.join("records/tasks/d/0-999/0-99/d-1-first.md")).expect("read");
    closed.split("---").nth(1).expect("header").to_owned()
}

#[test]
fn the_part_after_the_last_semicolon_is_read_with_hash_groups_removed_wherever_they_stand() {
    let dir = records();
    let root = dir.path();
    add_file(root, "docs/a.md");
    add_file(root, "docs/adr/b.md");
    add_file(root, "docs/roadmap.md");
    let said = ok(
        root,
        &[
            "done",
            "D-1",
            "Two rounds recorded: dated clauses in two ADRs; groups in settings.yaml; AGENTS.md and README.md say so; docs/adr/, docs/roadmap.md (a1b2c3d)",
        ],
    );
    assert!(!said.contains("not recorded in result"), "{said}");
    let header = header_of(root);
    assert!(header.contains("docs/adr/"), "{header}");
    assert!(header.contains("docs/roadmap.md"), "{header}");
    assert!(!header.contains("settings.yaml"), "{header}");
}

#[test]
fn a_hash_group_in_the_middle_does_not_hide_a_path_and_a_piece_with_spaces_is_reported() {
    let dir = records();
    let root = dir.path();
    add_file(root, "docs/a.md");
    add_file(root, "docs/b.md");
    let said = ok(
        root,
        &[
            "done",
            "D-1",
            "x; docs/a.md (abc1234, picked onto main as def5678), docs/b.md, see docs/my file.md",
        ],
    );
    let header = header_of(root);
    assert!(
        header.contains("docs/a.md") && header.contains("docs/b.md"),
        "{header}"
    );
    assert!(
        said.contains("docs/my file.md (not a single path)"),
        "{said}"
    );
}

#[test]
fn a_path_outside_the_repo_is_refused_and_a_markdown_link_gives_its_path() {
    let dir = records();
    let root = dir.path();
    add_file(root, "docs/a.md");
    let said = ok(
        root,
        &[
            "done",
            "D-1",
            "x; /etc/hosts, ../up/x.md, [the doc](docs/a.md)",
        ],
    );
    assert!(said.contains("/etc/hosts (outside the repo)"), "{said}");
    assert!(said.contains("../up/x.md (outside the repo)"), "{said}");
    assert!(!said.contains("docs/a.md"), "{said}");
    let header = header_of(root);
    assert!(
        header.contains("docs/a.md") && !header.contains("hosts"),
        "{header}"
    );
}

#[test]
fn an_existing_result_is_kept_and_not_duplicated() {
    for old in [
        "result: \"docs/a.md\"",
        "result: [\"docs/a.md\", \"an ADR\"]",
    ] {
        let dir = records();
        let root = dir.path();
        add_file(root, "docs/a.md");
        add_file(root, "docs/b.md");
        let file = root.join("records/tasks/d/0-999/0-99/d-1-first.md");
        let text = fs::read_to_string(&file)
            .expect("read")
            .replace("result: \"\"", old);
        fs::write(&file, text).expect("write");
        git(root, &["commit", "-qam", "result set by hand"]);
        ok(root, &["done", "D-1", "x; docs/a.md, docs/b.md"]);
        let header = header_of(root);
        assert_eq!(header.matches("docs/a.md").count(), 1, "{header}");
        assert!(header.contains("docs/b.md"), "{header}");
        assert_eq!(
            header.contains("an ADR"),
            old.contains("an ADR"),
            "{header}"
        );
    }
}

#[test]
fn the_flush_flag_does_not_bypass_the_flag_check() {
    let dir = records();
    let root = dir.path();
    assert!(fails(root, &["done", "D-1", "r", "--flush"]).contains("unknown flag --flush"));
    assert_eq!(subject(root), "base");
}

fn commits(root: &std::path::Path) -> usize {
    git(root, &["rev-list", "--count", "HEAD"])
        .parse()
        .expect("count")
}

#[test]
fn a_task_opened_with_its_brief_and_claimed_is_one_commit() {
    let dir = records();
    let root = dir.path();
    let before = commits(root);
    let out = run(
        root,
        &["task", "M1", "Sketch it", "--body", "--claim"],
        Some("What it needs.\n\nWhere it goes: docs/.\n"),
    );
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(!text(&out.stdout).contains("write what it needs"));
    assert_eq!(commits(root), before + 1);
    assert_eq!(subject(root), "records: feat-2 opened and claimed");
    assert_eq!(git(root, &["status", "--porcelain"]), "");
    let file =
        fs::read_to_string(root.join(dated("records/tasks", "feat-2-sketch-it.md"))).expect("read");
    assert!(file.contains("state: \"claimed\""), "{file}");
    assert!(
        file.ends_with("# feat-2 — Sketch it\n\nWhat it needs.\n\nWhere it goes: docs/.\n"),
        "{file}"
    );
}

#[test]
fn a_small_task_opened_and_done_in_one_commit_takes_its_result() {
    let dir = records();
    let root = dir.path();
    let before = commits(root);
    ok(
        root,
        &["task", "M1", "Fix a typo", "--done", "docs/a.md fixed"],
    );
    assert_eq!(commits(root), before + 1);
    assert_eq!(subject(root), "records: feat-2 opened and done");
    let file = fs::read_to_string(root.join(dated("records/tasks", "feat-2-fix-a-typo.md")))
        .expect("read");
    assert!(file.contains("state: \"done\""), "{file}");
    assert!(file.ends_with(": docs/a.md fixed\n"), "{file}");
    assert_eq!(git(root, &["status", "--porcelain"]), "");
}

#[test]
fn claim_and_done_together_an_empty_body_or_an_empty_result_are_refused_and_nothing_is_left() {
    let dir = records();
    let root = dir.path();
    let both = fails(root, &["task", "M1", "x", "--claim", "--done", "y"]);
    assert!(both.contains("not both"), "{both}");
    let empty = run(root, &["task", "M1", "x", "--body"], Some("  \n"));
    assert!(!empty.status.success());
    assert!(
        text(&empty.stderr).contains("empty"),
        "{}",
        text(&empty.stderr)
    );
    let blank = fails(root, &["task", "M1", "x", "--done", " "]);
    assert!(blank.contains("rolled back"), "{blank}");
    assert_eq!(git(root, &["status", "--porcelain", "-uall"]), "");
    assert_eq!(subject(root), "base");
}
