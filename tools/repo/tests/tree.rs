mod common;

use common::{repo, tree, write};
use std::fs;
use std::path::Path;
use std::process::{Command, Output};

fn neutral(command: &mut Command) -> &mut Command {
    command
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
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

fn read(root: &Path, path: &str) -> String {
    fs::read_to_string(root.join(path)).unwrap_or_default()
}

fn fixture() -> tempfile::TempDir {
    let dir = tree();
    let root = dir.path();
    write(
        root,
        "docs/a.md",
        "# A\n\nSee [b.md](b.md), [b's part](b.md#2-second) and [site](https://x.dev) and `[c](b.md)`.\n\n```\n[x](b.md)\n```\n",
    );
    write(
        root,
        "docs/b.md",
        "# B\n\n*Status: draft.*\n\nThe short answer, [back to a](a.md).\n\n## 1. First\n\nOne.\n\n## 2. Second\n\nTwo, [a](a.md).\n",
    );
    write(
        root,
        "records/requests/2026-11-26-ask.md",
        "---\nlinks: [b](../../docs/b.md)\n---\nsee [b](../../docs/b.md)\n",
    );
    write(root, "human_review/note.md", "see [b](../docs/b.md)\n");
    git(root, &["init", "-q"]);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "x"]);
    dir
}

#[test]
fn move_renames_with_git_and_rewrites_links_to_it_and_in_it() {
    let dir = fixture();
    let root = dir.path();
    let out = run(root, &["move", "docs/b.md", "docs/design/bee.md"]);
    assert!(out.status.success());
    assert!(!root.join("docs/b.md").exists());
    assert!(read(root, "docs/a.md").contains(
        "[design/bee.md](design/bee.md), [b's part](design/bee.md#2-second) and [site](https://x.dev) and `[c](b.md)`."
    ));
    assert!(read(root, "docs/design/bee.md").contains("[back to a](../a.md)"));
    assert!(read(root, "docs/a.md").contains("```\n[x](b.md)\n```"));
    assert!(git(root, &["status", "--short"]).contains("docs/b.md -> docs/design/bee.md"));
    assert!(String::from_utf8_lossy(&out.stdout).contains("changed docs/a.md"));
}

#[test]
fn move_leaves_a_requests_words_and_the_owners_folder_alone() {
    let dir = fixture();
    let root = dir.path();
    run(root, &["move", "docs/b.md", "docs/design/bee.md"]);
    assert_eq!(
        read(root, "records/requests/2026-11-26-ask.md"),
        "---\nlinks: [b](../../docs/design/bee.md)\n---\nsee [b](../../docs/b.md)\n"
    );
    assert_eq!(
        read(root, "human_review/note.md"),
        "see [b](../docs/b.md)\n"
    );
}

#[test]
fn move_rewrites_a_definition_and_follows_the_settings_places() {
    let dir = fixture();
    let root = dir.path();
    write(
        root,
        "docs/c.md",
        "# C\n\nSee [it][b].\n\n[b]: b.md#2-second\n[u]: https://x.dev\n",
    );
    write(root, "docs/reference/x.md", "# X\n");
    git(root, &["add", "-A"]);
    let out = run(root, &["move", "docs/reference", "docs/refs"]);
    assert!(out.status.success());
    assert!(read(root, "docs/conventions/settings.yaml").contains("reference: docs/refs/"));
    run(root, &["move", "docs/b.md", "docs/design/bee.md"]);
    assert!(read(root, "docs/c.md").ends_with("[b]: design/bee.md#2-second\n[u]: https://x.dev\n"));
}

#[test]
fn move_takes_a_folder_with_everything_in_it() {
    let dir = fixture();
    let root = dir.path();
    write(root, "docs/sub/c.md", "# C\n\n[a](../a.md)\n");
    write(root, "docs/d.md", "# D\n\nSee [c](sub/c.md).\n");
    git(root, &["add", "-A"]);
    run(root, &["move", "docs/sub", "docs/other"]);
    assert!(read(root, "docs/other/c.md").contains("[a](../a.md)"));
    assert!(read(root, "docs/d.md").contains("[c](other/c.md)"));
}

#[test]
fn split_cuts_a_doc_at_its_headings_into_a_folder() {
    let dir = fixture();
    let root = dir.path();
    let out = run(root, &["split", "docs/b.md"]);
    assert!(out.status.success());
    assert!(!root.join("docs/b.md").exists());
    let readme = read(root, "docs/b/README.md");
    assert!(readme.starts_with("# B\n\n*Status: draft.*"));
    assert!(readme.contains("The short answer, [back to a](../a.md)."));
    assert!(readme.contains("| [first.md](first.md) | 1. First |"));
    assert_eq!(
        read(root, "docs/b/second.md"),
        "# 2. Second\n\n*Part of [B](README.md).*\n\n## 2. Second\n\nTwo, [a](../a.md).\n"
    );
    assert!(
        read(root, "docs/a.md").contains("[b.md](b/README.md), [b's part](b/second.md#2-second)")
    );
}

#[test]
fn a_bad_command_prints_the_usage_and_fails() {
    let dir = fixture();
    let (ok, out) = repo(dir.path(), &["move", "docs/b.md"]);
    assert!(!ok);
    assert!(out.contains("usage: move <from> <to> | split <doc>"));
}

#[test]
fn move_refuses_an_existing_target_a_missing_source_and_an_untracked_one() {
    let dir = fixture();
    let root = dir.path();
    write(root, "docs/loose.md", "# Loose\n");
    let (a, b) = (read(root, "docs/a.md"), read(root, "docs/b.md"));
    for args in [
        ["move", "docs/b.md", "docs/a.md"],
        ["move", "docs/none.md", "docs/new.md"],
        ["move", "docs/loose.md", "docs/new.md"],
    ] {
        assert!(!run(root, &args).status.success());
    }
    assert_eq!((read(root, "docs/a.md"), read(root, "docs/b.md")), (a, b));
    assert!(root.join("docs/loose.md").exists() && !root.join("docs/new.md").exists());
}
