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
        out.contains("docs/extra.md  S-8  not in docs/README.md"),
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
