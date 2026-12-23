mod common;

use common::{tree, write};
use std::fs;
use std::path::Path;
use std::process::{Command, Output};

fn neutral(command: &mut Command) -> &mut Command {
    command
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@t")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@t")
        .env_remove("REPO_COMMIT_INDEX")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
}

fn git(root: &Path, args: &[&str]) -> String {
    let out = neutral(Command::new("git").args(args).current_dir(root))
        .output()
        .expect("git");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn run(root: &Path, args: &[&str]) -> Output {
    neutral(
        Command::new(env!("CARGO_BIN_EXE_repo"))
            .args(args)
            .current_dir(root),
    )
    .output()
    .expect("run")
}

fn said(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

fn read(root: &Path, path: &str) -> String {
    fs::read_to_string(root.join(path)).unwrap_or_default()
}

fn adr(n: u32, title: &str, date: &str, extra: &str) -> String {
    format!(
        "---\nid: \"ADR-000{n}\"\nstatus: \"accepted\"\ndate: \"{date}\"\ntopic: \"records\"\nsummary: \"{title}\"\nstatus_note: \"\"\n{extra}---\n# ADR-000{n} — {title}\n\n- **Status:** accepted · **Date:** {date}\n"
    )
}

fn fixture() -> tempfile::TempDir {
    let dir = tree();
    let root = dir.path();
    write(root, ".gitignore", ".index/\n");
    write(root, "docs/adr/README.md", "# Decisions\n\nIntro.\n");
    write(
        root,
        "docs/adr/0001-one.md",
        &adr(1, "One", "2026-11-30", "amends: []\n"),
    );
    let two = adr(2, "Two", "2026-12-18", "amends: [\"ADR-0001\"]\n")
        + "\nIt amends [ADR-0001](0001-one.md).\n";
    write(root, "docs/adr/0002-two.md", &two);
    write(
        root,
        "docs/guide.md",
        "# Guide\n*Status: draft.*\n\nSee [ADR-0002](adr/0002-two.md).\n",
    );
    run(root, &["lists"]);
    git(root, &["init", "-q", "-b", "main"]);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "x"]);
    dir
}

#[test]
fn adrs_move_to_their_dates_with_word_ids_in_header_heading_and_amends() {
    let dir = fixture();
    let root = dir.path();
    let out = run(root, &["move-to-dates", "--task", "feat-113"]);
    assert!(out.status.success(), "{}", said(&out));
    assert!(!said(&out).contains("renumbered"), "{}", said(&out));
    let one = read(root, "docs/adr/2026/11/adr-1-one.md");
    assert!(
        one.contains("id: \"adr-1\"\n") && one.contains("# adr-1 — One"),
        "{one}"
    );
    assert!(!one.contains("alias"), "{one}");
    let two = read(root, "docs/adr/2026/12/adr-2-two.md");
    assert!(two.contains("amends: [\"adr-1\"]"), "{two}");
    let again = run(root, &["move-to-dates"]);
    assert!(said(&again).contains("nothing to move"), "{}", said(&again));
}

#[test]
fn links_and_lists_follow_the_adrs_in_one_commit_naming_its_task() {
    let dir = fixture();
    let root = dir.path();
    run(root, &["move-to-dates", "--task", "feat-113"]);
    let two = read(root, "docs/adr/2026/12/adr-2-two.md");
    assert!(two.contains("[ADR-0001](../11/adr-1-one.md)"), "{two}");
    assert!(read(root, "docs/guide.md").contains("(adr/2026/12/adr-2-two.md)"));
    let list = read(root, "docs/adr/README.md");
    let row = "- [adr-1](2026/11/adr-1-one.md) One; amended by adr-2";
    assert!(list.contains(row), "{list}");
    assert!(read(root, "docs/adr/2026/12/README.md").contains("[adr-2-two.md](adr-2-two.md)"));
    assert!(git(root, &["log", "-1", "--format=%B"]).contains("\nTree-Move: feat-113"));
    assert!(git(root, &["status", "--porcelain"]).is_empty());
}

fn check_with(root: &Path, message: &str) -> String {
    write(root, ".index/message.txt", message);
    let out = run(root, &["check", "--message", ".index/message.txt"]);
    String::from_utf8_lossy(&out.stdout).into_owned()
}

#[test]
fn the_moved_tree_passes_the_check_with_its_tree_move_line_and_old_ids_still_find_them() {
    let dir = fixture();
    let root = dir.path();
    run(root, &["move-to-dates", "--task", "feat-113"]);
    git(root, &["reset", "-q", "--soft", "HEAD~1"]);
    let with = check_with(root, "x\n\nTree-Move: feat-113\n");
    assert!(with.contains("structure: 0 failures"), "{with}");
    let without = check_with(root, "x\n");
    assert!(without.contains("without a Tree-Move: line"), "{without}");
    let found = said(&run(root, &["find", "ADR-0002"]));
    assert!(found.contains("docs/adr/2026/12/adr-2-two.md"), "{found}");
}

#[test]
fn an_adr_out_of_its_dates_folder_or_not_its_files_number_fails() {
    let dir = fixture();
    let root = dir.path();
    run(root, &["move-to-dates"]);
    let path = "docs/adr/2026/12/adr-2-two.md";
    let text = read(root, path).replace("2026-12-18", "2026-11-18");
    write(root, path, &text.replace("id: \"adr-2\"", "id: \"adr-3\""));
    let out = check_with(root, "x\n");
    assert!(
        out.contains(&format!(
            "{path}  S-3  filed by its date: its date is not in 2026-12"
        )),
        "{out}"
    );
    assert!(
        out.contains(&format!(
            "{path}  S-5  its id adr-3 is not its file's, adr-2"
        )),
        "{out}"
    );
}

#[test]
fn a_bare_path_to_an_adr_follows_it_and_a_requests_words_do_not() {
    let dir = fixture();
    let root = dir.path();
    let role = "---\nreadsWhen: { \"x\": [docs/adr/0002-two.md] }\n---\n# r\n";
    write(root, "docs/roles/r.md", role);
    let words = "## msg-20261130-1 · 09:00\n\n```\nsee docs/adr/0002-two.md\n```\n";
    write(root, "records/requests/2026/11/2026-11-30-1-x.md", words);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "more"]);
    run(root, &["move-to-dates"]);
    assert!(read(root, "docs/roles/r.md").contains("[docs/adr/2026/12/adr-2-two.md]"));
    let kept = read(root, "records/requests/2026/11/2026-11-30-1-x.md");
    assert_eq!(kept, words);
}
