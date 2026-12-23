mod common;

use common::{repo, tree, write};

fn seeded() -> tempfile::TempDir {
    let dir = tree();
    write(
        dir.path(),
        "records/tasks/d/d-9-go.md",
        "---\nid: \"D-9\"\nmilestone: \"M1\"\nstate: \"claimed\"\ntitle: \"go\"\nresult: []\nfrom: [\"R-20261130-2\"]\n---\n# D-9 go\n\nDo it.\n",
    );
    write(
        dir.path(),
        "records/tasks/d/d-10-moved.md",
        "---\nid: \"design-10\"\nalias: \"D-10\"\nmilestone: \"M1\"\nstate: \"open\"\ntitle: \"moved\"\nresult: []\nfrom: [\"msg-20261130-2\"]\n---\n# design-10 moved\n\nHeld.\n",
    );
    write(
        dir.path(),
        "records/requests/2026/11/2026-11-30-1-x.md",
        "---\ndate: \"2026-11-30\"\nmessages: 1\n---\n# x\n\n## R-20261130-2 · 10:05\n\n```\nMake it blue.\n```\n",
    );
    write(dir.path(), "docs/a.md", "# A\n\nSee D-9, and also D-10.\n");
    dir
}

#[test]
fn context_reads_a_word_id_and_an_old_one_to_the_same_task() {
    let dir = seeded();
    let (ok, word) = repo(dir.path(), &["context", "design-9"]);
    let (_, old) = repo(dir.path(), &["context", "D-9"]);
    assert!(
        ok && word.contains("# D-9 go") && word.contains("docs/a.md"),
        "{word}"
    );
    assert_eq!(word, old);
    let (ok, moved) = repo(dir.path(), &["context", "D-10"]);
    assert!(ok && moved.contains("# design-10 moved"), "{moved}");
    assert!(!repo(dir.path(), &["context", "design-99"]).0);
}

#[test]
fn context_reads_a_word_message_in_a_tasks_from_list() {
    let dir = seeded();
    let (ok, out) = repo(dir.path(), &["context", "D-10"]);
    assert!(ok && out.contains("Make it blue."), "{out}");
}

#[test]
fn related_and_find_give_the_same_answer_for_both_forms() {
    let dir = seeded();
    let (_, word) = repo(dir.path(), &["related", "design-9"]);
    let (_, old) = repo(dir.path(), &["related", "D-9"]);
    assert!(word.contains("docs/a.md"), "{word}");
    assert_eq!(word, old);
    let (_, found_word) = repo(dir.path(), &["find", "design-10"]);
    let (_, found_old) = repo(dir.path(), &["find", "D-10"]);
    assert!(found_word.contains("d-10-moved.md"), "{found_word}");
    assert_eq!(found_word, found_old);
    let (_, unrelated) = repo(dir.path(), &["find", "phase-2"]);
    assert!(!unrelated.contains("design-10"), "{unrelated}");
}

#[test]
fn a_message_is_found_by_both_forms_and_a_wrong_case_or_kind_is_not_an_id() {
    let dir = seeded();
    write(
        dir.path(),
        "docs/b.md",
        "# B\n\nThe owner said R-20261130-2 and later msg-20261130-2 again.\n",
    );
    let (_, new) = repo(dir.path(), &["find", "msg-20261130-2"]);
    let (_, old) = repo(dir.path(), &["find", "R-20261130-2"]);
    assert!(new.contains("docs/b.md"), "{new}");
    assert_eq!(new, old);
    let (_, related_new) = repo(dir.path(), &["related", "msg-20261130-2"]);
    let (_, related_old) = repo(dir.path(), &["related", "R-20261130-2"]);
    assert_eq!(related_new, related_old);
    assert!(!repo(dir.path(), &["context", "d-9"]).0);
    assert!(!repo(dir.path(), &["context", "build-9"]).0);
}

#[test]
fn an_id_two_records_hold_is_reported_not_searched_as_text() {
    let dir = seeded();
    write(
        dir.path(),
        "records/tasks/d/d-90-twin.md",
        "---\nid: \"D-9\"\nmilestone: \"M1\"\nstate: \"open\"\ntitle: \"twin\"\nresult: []\nfrom: []\n---\n# D-9 twin\n",
    );
    for command in ["find", "related", "progress"] {
        let out = std::process::Command::new(env!("CARGO_BIN_EXE_repo"))
            .args([command, "design-9"])
            .current_dir(dir.path())
            .output()
            .expect("run");
        let said = String::from_utf8_lossy(&out.stderr);
        assert!(
            !out.status.success() && said.contains("more than one record"),
            "{command}: {said}"
        );
    }
}
