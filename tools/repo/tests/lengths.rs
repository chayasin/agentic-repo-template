mod common;

use common::{repo, tree, write};
use std::fs;
use std::path::Path;

fn check(root: &Path) -> (bool, String) {
    repo(root, &["check"])
}

fn doc(root: &Path, path: &str, filler: usize) {
    let body = "x\n".repeat(filler);
    write(root, path, &format!("# T\n\n*Status: draft.*\n\n{body}"));
}

fn listed(root: &Path, name: &str, filler: usize) {
    doc(root, &format!("docs/{name}"), filler);
    let readme = root.join("docs/README.md");
    let old = fs::read_to_string(&readme).expect("readme");
    fs::write(readme, format!("{old}- [{name}]({name})\n")).expect("write");
}

fn without_always_loaded(root: &Path) {
    let path = root.join("docs/conventions/settings.yaml");
    let settings = fs::read_to_string(&path).expect("settings");
    let without: String = settings
        .lines()
        .filter(|l| !l.trim_start().starts_with("alwaysLoaded:"))
        .map(|l| format!("{l}\n"))
        .collect();
    assert_ne!(without, settings);
    fs::write(&path, without).expect("write");
}

fn assert_has(text: &str, wants: &[&str]) {
    for want in wants {
        assert!(text.contains(want), "{want}\n{text}");
    }
}

#[test]
fn over_the_aim_an_always_loaded_file_warns() {
    let dir = tree();
    let root = dir.path();
    doc(root, "docs/roles/builder.md", 110);
    let (_, text) = check(root);
    assert_has(
        &text,
        &["docs/roles/builder.md  S-4 warn  114 lines, over the aim of 100"],
    );
}

#[test]
fn over_the_aim_a_file_not_always_loaded_says_nothing() {
    let dir = tree();
    let root = dir.path();
    listed(root, "long.md", 110);
    listed(root, "roles.md", 110);
    let (ok, text) = check(root);
    assert!(ok, "{text}");
    assert!(!text.contains("  S-4"), "{text}");
}

#[test]
fn over_the_limit_a_file_not_always_loaded_fails() {
    let dir = tree();
    let root = dir.path();
    listed(root, "huge.md", 147);
    let (ok, text) = check(root);
    assert!(!ok, "{text}");
    assert_has(
        &text,
        &["docs/huge.md  S-4  151 lines, over the limit of 150"],
    );
}

#[test]
fn over_the_limit_an_always_loaded_file_fails() {
    let dir = tree();
    let root = dir.path();
    let agents = fs::read_to_string(root.join("AGENTS.md")).expect("agents");
    write(root, "AGENTS.md", &format!("{agents}{}", "x\n".repeat(150)));
    doc(root, "docs/roles/builder.md", 160);
    let (ok, text) = check(root);
    assert!(!ok, "{text}");
    assert_has(
        &text,
        &[
            "AGENTS.md  S-4  162 lines, over the limit of 150",
            "docs/roles/builder.md  S-4  164 lines, over the limit of 150",
        ],
    );
}

#[test]
fn an_adr_has_no_aim_of_its_own_and_fails_over_the_limit_as_every_doc_does() {
    let dir = tree();
    let root = dir.path();
    doc(root, "docs/adr/template/tadr-1-t.md", 90);
    let (_, text) = check(root);
    assert!(!text.contains("tadr-1-t.md  S-4"), "{text}");
    doc(root, "docs/adr/template/tadr-1-t.md", 147);
    let (ok, text) = check(root);
    assert!(!ok, "{text}");
    assert_has(
        &text,
        &["docs/adr/template/tadr-1-t.md  S-4  151 lines, over the limit of 150"],
    );
}

#[test]
fn with_always_loaded_absent_every_file_warns_over_the_aim_and_fails_over_the_limit() {
    let dir = tree();
    let root = dir.path();
    without_always_loaded(root);
    listed(root, "long.md", 110);
    listed(root, "huge.md", 160);
    let (ok, text) = check(root);
    assert!(!ok, "{text}");
    assert_has(
        &text,
        &[
            "docs/long.md  S-4 warn  114 lines, over the aim of 100",
            "docs/huge.md  S-4  164 lines, over the limit of 150",
        ],
    );
}

#[test]
fn the_commit_message_check_refuses_a_file_over_the_limit() {
    let dir = tree();
    let root = dir.path();
    write(root, ".index/message.txt", "D-1 a doc\n");
    let message = ["check", "--message", ".index/message.txt"];
    listed(root, "long.md", 110);
    let (ok, text) = repo(root, &message);
    assert!(ok, "{text}");
    listed(root, "huge.md", 160);
    let (ok, text) = repo(root, &message);
    assert!(!ok, "{text}");
    assert_has(
        &text,
        &["docs/huge.md  S-4  164 lines, over the limit of 150"],
    );
}
