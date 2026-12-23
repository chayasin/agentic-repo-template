use crate::fixtures::{OLD_REQUEST, REQUEST, check, messages, moved, old_tree, paths};
use crate::support::{commit, committed, git, old_settings, without_places, write};

#[test]
fn records_move_with_a_tree_move_line_and_a_request_byte_for_byte() {
    let dir = old_tree();
    let root = dir.path();
    moved(root, None);
    let without = check(root, None, None);
    assert_eq!(
        without,
        [
            format!("{OLD_REQUEST}  S-9  moved to {REQUEST} without a Tree-Move: line in the commit message"),
            "tasks/d-1-one.md  S-9  moved to records/tasks/d-1-one.md without a Tree-Move: line in the commit message".to_owned(),
        ]
    );
    assert!(check(root, Some("D-27 Move\n\nTree-Move: D-27 step 8\n"), None).is_empty());
}

#[test]
fn a_request_moved_with_a_change_fails_even_with_a_tree_move_line() {
    let dir = old_tree();
    let root = dir.path();
    moved(root, Some("reworded\n"));
    assert_eq!(
        messages(&check(root, Some("Tree-Move: D-27\n"), None)),
        ["a request moved with a change to the owner's words; they move byte for byte"]
    );
}

#[test]
fn a_moved_requests_header_may_change_in_its_links_only() {
    let request = "---\nsummary: \"See [docs](../conventions/docs.md)\"\n---\nthe words\n";
    let dir = committed(
        &old_settings(),
        &[(OLD_REQUEST, request), ("tasks/d-1-one.md", "t\n")],
    );
    let root = dir.path();
    moved(
        root,
        Some(&request.replace("../conventions", "../../docs/conventions")),
    );
    assert!(check(root, Some("Tree-Move: D-27\n"), None).is_empty());
    write(root, REQUEST, &request.replace("See", "Read"));
    assert_eq!(
        messages(&check(root, Some("Tree-Move: D-27\n"), None)),
        ["a request's header changed on a move beyond its links"]
    );
}

#[test]
fn the_line_is_still_asked_for_when_mains_settings_are_older_than_the_places() {
    let dir = committed(
        &without_places(&old_settings()),
        &[(OLD_REQUEST, "the words\n"), ("tasks/d-1-one.md", "t\n")],
    );
    let root = dir.path();
    git(root, &["checkout", "-qb", "feature/d-1-one"]);
    write(root, "docs/conventions/settings.yaml", &old_settings());
    commit(root, "places");
    moved(root, None);
    assert_eq!(
        paths(&check(root, None, None)),
        [OLD_REQUEST, "tasks/d-1-one.md"]
    );
}

#[test]
fn a_record_made_after_main_moved_and_a_moved_requests_words_edited_later_are_seen() {
    let dir = committed(&old_settings(), &[(OLD_REQUEST, "the words\n")]);
    let root = dir.path();
    git(root, &["checkout", "-qb", "feature/d-1-one"]);
    write(root, "tasks/d-1-one.md", "task\n");
    commit(root, "task");
    moved(root, None);
    assert!(
        messages(&check(root, None, None)).contains(
            &"moved to records/tasks/d-1-one.md without a Tree-Move: line in the commit message"
                .to_owned()
        )
    );
    commit(root, "move");
    write(root, REQUEST, "reworded\n");
    assert_eq!(
        check(root, None, None),
        [
            format!(
                "{REQUEST}  S-9  the owner's words in a request changed or went; they never change"
            ),
            format!(
                "{OLD_REQUEST}  S-9  a request moved with a change to the owner's words; they move byte for byte"
            ),
        ]
    );
}

#[test]
fn a_move_an_earlier_commit_made_is_not_asked_for_again() {
    let dir = old_tree();
    let root = dir.path();
    git(root, &["checkout", "-qb", "feature/d-1-one"]);
    moved(root, None);
    commit(root, "move");
    write(root, "docs/guide.md", "# Guide\n\nLater.\n");
    assert!(check(root, None, None).is_empty());
}

#[test]
fn an_adr_filed_by_date_under_its_word_id_is_a_move_and_asks_for_the_line() {
    let dir = old_tree();
    let root = dir.path();
    std::fs::create_dir_all(root.join("docs/adr/2026/11")).expect("mkdir");
    git(
        root,
        &[
            "mv",
            "docs/adr/0001-one-thing.md",
            "docs/adr/2026/11/adr-1-one-thing.md",
        ],
    );
    assert_eq!(
        messages(&check(root, None, None)),
        [
            "moved to docs/adr/2026/11/adr-1-one-thing.md without a Tree-Move: line in the commit message"
        ]
    );
    assert!(check(root, Some("x\n\nTree-Move: feat-113\n"), None).is_empty());
    git(
        root,
        &[
            "mv",
            "docs/adr/2026/11/adr-1-one-thing.md",
            "docs/adr/2026/11/adr-2-one-thing.md",
        ],
    );
    assert_eq!(
        messages(&check(root, Some("Tree-Move: feat-113\n"), None)),
        ["an ADR went; supersede it instead"]
    );
}
