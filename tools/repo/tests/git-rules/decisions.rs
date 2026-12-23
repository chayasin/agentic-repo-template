use crate::gate::recorded;
use crate::support::{commit, committed, git, lines_of, new_settings, write};
use std::fs;
use std::path::Path;
use std::process::Command;

const OLD: &str = "docs/adr/2026/11/adr-3-x.md";
const NEW: &str = "docs/adr/template/tadr-3-x.md";

fn adr(word: &str, status: &str, body: &str) -> String {
    format!(
        "---\nid: \"{word}-3\"\nstatus: \"{status}\"\n---\n# {word}-3 — X\n\n{body} See [{word}-1]({word}-1-a.md).\n"
    )
}

fn root_commit(root: &Path) -> String {
    let out = Command::new("git")
        .args(["rev-list", "--max-parents=0", "HEAD"])
        .current_dir(root)
        .output()
        .expect("git");
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

fn settings_naming(commit: &str) -> String {
    let settings = new_settings();
    let line = settings
        .lines()
        .find(|l| l.starts_with("  templateCommit: "))
        .expect("templateCommit");
    settings.replace(line, &format!("  templateCommit: {commit}"))
}

fn tree(template: bool) -> tempfile::TempDir {
    let dir = committed(&new_settings(), &[(OLD, &adr("adr", "proposed", "Words."))]);
    let root = dir.path();
    let named = if template {
        root_commit(root)
    } else {
        "0".repeat(40)
    };
    write(
        root,
        "docs/conventions/settings.yaml",
        &settings_naming(&named),
    );
    commit(root, "settings");
    dir
}

fn moved(root: &Path, to: &str, text: &str, message: &str) -> Vec<String> {
    fs::remove_file(root.join(OLD)).expect("rm");
    write(root, to, text);
    git(root, &["add", "-A"]);
    lines_of(root, Some(message), None, &["  S-9  "])
}

#[test]
fn the_templates_adr_may_move_to_its_folder_with_a_tree_move_line_and_the_same_words() {
    let dir = tree(true);
    let text = adr("tadr", "proposed", "Words.");
    let got = moved(dir.path(), NEW, &text, "x\n\nTree-Move: design-127\n");
    assert!(got.is_empty(), "{got:?}");
}

#[test]
fn the_move_is_refused_without_the_line_with_new_words_a_new_number_or_in_a_project() {
    let line = "x\n\nTree-Move: design-127\n";
    let same = adr("tadr", "proposed", "Words.");
    let changed = adr("tadr", "proposed", "Other words.");
    let accepted = adr("tadr", "accepted", "Words.");
    for (template, to, text, message) in [
        (true, NEW, &same, "x\n"),
        (true, NEW, &changed, line),
        (true, NEW, &accepted, line),
        (true, "docs/adr/template/tadr-4-x.md", &same, line),
        (true, "docs/adr/template/tadr-3-y.md", &same, line),
        (false, NEW, &same, line),
    ] {
        let dir = tree(template);
        let got = moved(dir.path(), to, text, message);
        assert!(got.iter().any(|l| l.starts_with(OLD)), "{to} {got:?}");
    }
}

#[test]
fn a_move_already_committed_on_the_branch_asks_for_no_line_again_but_keeps_its_words() {
    let dir = tree(true);
    let root = dir.path();
    git(root, &["checkout", "-q", "-b", "feature/feat-1-x"]);
    let line = "x\n\nTree-Move: design-127\n";
    let text = adr("tadr", "proposed", "Words.");
    assert!(!moved(root, NEW, &text, "x\n").is_empty());
    commit(root, line);
    assert!(lines_of(root, None, None, &["  S-9  "]).is_empty());
    write(root, NEW, &adr("tadr", "proposed", "Other words."));
    commit(root, "reworded");
    for message in [None, Some(line)] {
        let got = lines_of(root, message, None, &["  S-9  "]);
        assert!(got.iter().any(|l| l.starts_with(OLD)), "{got:?}");
    }
}

#[test]
fn a_templates_adr_that_goes_is_refused_even_with_the_line() {
    let dir = tree(true);
    let root = dir.path();
    write(root, NEW, &adr("tadr", "proposed", "Words."));
    commit(root, "a tadr");
    fs::remove_file(root.join(NEW)).expect("rm");
    write(
        root,
        "docs/adr/tadr-3-x.md",
        &adr("tadr", "proposed", "Words."),
    );
    git(root, &["add", "-A"]);
    let got = lines_of(
        root,
        Some("x\n\nTree-Move: design-127\n"),
        None,
        &["  S-9  "],
    );
    assert!(got.iter().any(|l| l.starts_with(NEW)), "{got:?}");
}

#[test]
fn a_templates_adr_set_to_accepted_needs_the_owners_line() {
    let dir = committed(&new_settings(), &[(NEW, &adr("tadr", "proposed", "W."))]);
    let root = dir.path();
    recorded(
        root,
        "records/requests",
        "2026-12-01",
        "msg-20261201-1 · 09:00 · hook",
    );
    git(root, &["checkout", "-q", "-b", "feature/feat-1-x"]);
    write(root, NEW, &adr("tadr", "accepted", "W."));
    git(root, &["add", "-A"]);
    let gate = |message: &str| lines_of(root, Some(message), None, &["  S-26  "]);
    assert_eq!(gate("x\n").len(), 1);
    assert!(gate("x\n\nOwner-Approved: msg-20261201-1\n").is_empty());
}

#[test]
fn an_accepted_status_in_any_yaml_spelling_needs_the_owners_line_for_both_words() {
    let dir = committed(&new_settings(), &[]);
    let root = dir.path();
    git(root, &["checkout", "-q", "-b", "feature/feat-1-x"]);
    for (path, word) in [(NEW, "tadr"), (OLD, "adr")] {
        for spelled in [
            "status: accepted # ok",
            "\"status\": accepted",
            "status:\n  accepted",
            "status: !!str accepted",
        ] {
            let text = adr(word, "accepted", "W.").replace("status: \"accepted\"", spelled);
            assert!(text.contains(spelled));
            write(root, path, &text);
            git(root, &["add", "-A"]);
            let got = lines_of(root, Some("x\n"), None, &["  S-26  "]);
            assert!(got.iter().any(|l| l.starts_with(path)), "{spelled} {got:?}");
        }
    }
}
