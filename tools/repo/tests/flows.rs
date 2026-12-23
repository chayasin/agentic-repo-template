mod common;

use common::{repo, tree, write};
use std::fs;
#[test]
fn find_returns_english_and_thai_hits_with_a_snippet() {
    let dir = tree();
    let (_, english) = repo(dir.path(), &["find", "review agent"]);
    assert!(english.contains("docs/guide.md:3  Search  · "), "{english}");
    assert!(english.contains("[review] [agent]"), "{english}");
    let (_, thai) = repo(dir.path(), &["find", "ภาษาไทย"]);
    assert!(thai.contains("docs/guide.md:3"), "{thai}");
}

#[test]
fn find_with_only_flags_lists_the_files_they_pick_and_refuses_an_unknown_flag() {
    let dir = tree();
    let (ok, listed) = repo(dir.path(), &["find", "--under", "docs/guide"]);
    assert!(ok && listed.contains("docs/guide.md:"), "{listed}");
    assert!(!listed.contains("docs/README.md"), "{listed}");
    let (ok, _) = repo(dir.path(), &["find", "--colour", "x"]);
    assert!(!ok);
}

#[test]
fn find_lists_tasks_by_their_state() {
    let dir = tree();
    let task = |id: &str, state: &str| {
        format!("---\nid: \"D-{id}\"\nstate: \"{state}\"\ntitle: \"T\"\n---\n# D-{id} — T\n")
    };
    let tasks = "records/tasks/d/0-999/0-99";
    write(
        dir.path(),
        &format!("{tasks}/d-1-one.md"),
        &task("1", "done"),
    );
    write(
        dir.path(),
        &format!("{tasks}/d-2-two.md"),
        &task("2", "open"),
    );
    let (ok, done) = repo(dir.path(), &["find", "--kind", "task", "--status", "done"]);
    assert!(
        ok && done.contains("d-1-one.md") && !done.contains("d-2-two.md"),
        "{done}"
    );
}

#[test]
fn find_with_only_flags_lists_every_match_past_ten() {
    let dir = tree();
    for n in 1..=12 {
        let text = format!("---\nid: \"D-{n}\"\nstate: \"done\"\ntitle: \"T\"\n---\n# D-{n} — T\n");
        write(
            dir.path(),
            &format!("records/tasks/d/0-999/0-99/d-{n}-x.md"),
            &text,
        );
    }
    let (_, all) = repo(dir.path(), &["find", "--kind", "task", "--status", "done"]);
    assert_eq!(all.lines().count(), 12, "{all}");
}

#[test]
fn a_records_header_state_wins_over_a_status_line_in_its_body() {
    let dir = tree();
    let text =
        "---\nid: \"D-1\"\nstate: \"done\"\ntitle: \"T\"\n---\n# D-1 — T\n*Status: draft.*\n";
    write(dir.path(), "records/tasks/d/0-999/0-99/d-1-x.md", text);
    let (_, found) = repo(dir.path(), &["find", "--kind", "task", "--status", "done"]);
    assert!(found.contains("d-1-x.md"), "{found}");
}

#[test]
fn find_lists_requests_by_their_folder() {
    let dir = tree();
    write(
        dir.path(),
        "records/requests/2026/11/2026-11-30-1-a.md",
        "# R-1\n",
    );
    write(
        dir.path(),
        "records/requests/2026/12/2026-12-01-1-b.md",
        "# R-2\n",
    );
    let (_, month) = repo(
        dir.path(),
        &[
            "find",
            "--kind",
            "request",
            "--under",
            "records/requests/2026/11",
        ],
    );
    assert!(
        month.contains("2026-11-30-1-a.md") && !month.contains("2026-12"),
        "{month}"
    );
}

#[test]
fn check_fails_a_broken_link_and_a_file_missing_from_its_map() {
    let dir = tree();
    assert!(repo(dir.path(), &["check"]).0);
    write(
        dir.path(),
        "docs/extra.md",
        "# Extra\n\nSee [gone](gone.md) and [g](guide.md#nope).\n",
    );
    let (ok, out) = repo(dir.path(), &["check"]);
    assert!(!ok);
    assert!(
        out.contains("docs/extra.md:3  S-6  no file docs/gone.md"),
        "{out}"
    );
    assert!(
        out.contains("S-6  no heading #nope in docs/guide.md"),
        "{out}"
    );
    assert!(
        out.contains("docs/extra.md  S-8 warn  not in docs/README.md"),
        "{out}"
    );
}

#[test]
fn links_to_the_tools_examples_pass_only_in_a_copy_with_none() {
    let dir = tree();
    write(
        dir.path(),
        "docs/extra.md",
        "# Extra\n\nSee [e](../tools/repo/contracts/a.example.json), [c](../tools/repo/contracts/a.cases.tsv).\n",
    );
    let (_, out) = repo(dir.path(), &["check"]);
    assert!(!out.contains("S-6"), "{out}");
    write(dir.path(), "tools/repo/contracts/b.example.json", "{}\n");
    let (ok, out) = repo(dir.path(), &["check"]);
    assert!(!ok);
    assert!(
        out.contains("S-6  no file tools/repo/contracts/a.example.json"),
        "{out}"
    );
    assert!(
        out.contains("S-6  no file tools/repo/contracts/a.cases.tsv"),
        "{out}"
    );
}

#[test]
fn a_second_run_reads_nothing_and_a_removed_file_leaves_the_index() {
    let dir = tree();
    repo(dir.path(), &["index"]);
    assert!(
        repo(dir.path(), &["index"])
            .1
            .contains("0 changed, 0 removed")
    );
    fs::remove_file(dir.path().join("docs/guide.md")).expect("rm");
    assert!(repo(dir.path(), &["index"]).1.contains("1 removed"));
}
