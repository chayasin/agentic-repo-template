mod common;

use common::{repo, tree, write};
use std::fs;
use std::path::Path;

fn lines_of(root: &Path, check: &str) -> Vec<String> {
    let (_, out) = repo(root, &["check"]);
    let tag = format!("  {check}  ");
    out.lines()
        .filter(|l| l.contains(&tag))
        .map(str::to_owned)
        .collect()
}

const CHAPTER: &str = "---\nmilestone: M1\nfrom: \"2026-11-30\"\nto: \"2026-12-31\"\nby: retro-5\nends: false\nfrozen: [docs/old.md]\n---\n# 01 — Design\n\n## Built\n- The contracts (design-74).\n\n## Decisions\n- adr-11.\n\n## Lessons\n- lesson-3 kept.\n\n## Numbers\n- 40 tasks done (retro-5).\n";

fn with_chapter() -> tempfile::TempDir {
    let dir = tree();
    let root = dir.path();
    write(
        root,
        "records/tasks/2026/12/retro-5-the-retro.md",
        "---\nid: \"retro-5\"\nkind: \"retro\"\nmilestone: \"M1\"\nstate: \"done\"\nopened: \"2026-12-19\"\ndone: \"2026-12-19\"\ntitle: \"R\"\n---\n# retro-5 — R\n",
    );
    write(
        root,
        "docs/old.md",
        "# Old\n\n*Status: accepted, historical, 2026-11-30.*\n",
    );
    write(root, "docs/history/01-design.md", CHAPTER);
    dir
}

fn read_index(root: &Path) -> String {
    fs::read_to_string(root.join("docs/history/README.md")).expect("index")
}

#[test]
fn lists_writes_the_history_index_a_row_a_chapter_and_check_passes() {
    let dir = with_chapter();
    let root = dir.path();
    let docs = fs::read_to_string(root.join("docs/README.md")).expect("map");
    write(
        root,
        "docs/README.md",
        &format!("{docs}- [history/](history/README.md)\n- [old.md](old.md)\n"),
    );
    let (ok, out) = repo(root, &["lists"]);
    assert!(ok, "{out}");
    let index = read_index(root);
    assert!(
        index.contains("| [01](01-design.md) | Design | M1 | 2026-11-30 | 2026-12-31 |\n"),
        "{index}"
    );
    assert!(index.lines().count() < 150, "{index}");
    let path = "docs/conventions/settings.yaml";
    let settings = fs::read_to_string(root.join(path)).expect("settings");
    let exempt = settings.replace("noStatus: [", "noStatus: [docs/history/, ");
    write(root, path, &exempt);
    let (ok, out) = repo(root, &["check"]);
    assert!(ok, "{out}");
    assert!(!out.contains("docs/history"), "{out}");
}

#[test]
fn lists_keeps_a_chapter_with_a_broken_header_and_check_reports_it() {
    let dir = with_chapter();
    let root = dir.path();
    write(root, "docs/history/02-bad.md", "---\nmilestone: [\n---\n");
    let (ok, out) = repo(root, &["lists"]);
    assert!(ok, "{out}");
    let index = read_index(root);
    assert!(
        index.contains("| [02](02-bad.md) | — | — | — | — |\n"),
        "{index}"
    );
    let found = lines_of(root, "S-27").join("\n");
    assert!(found.contains("02-bad.md"), "{found}");
}

#[test]
fn lists_makes_no_history_folder_and_leaves_no_stale_index() {
    let dir = tree();
    let root = dir.path();
    repo(root, &["lists"]);
    assert!(!root.join("docs/history").exists());
    let dir = with_chapter();
    let root = dir.path();
    repo(root, &["lists"]);
    assert!(root.join("docs/history/README.md").exists());
    fs::remove_file(root.join("docs/history/01-design.md")).expect("rm");
    repo(root, &["lists"]);
    assert!(!root.join("docs/history").exists());
}

#[test]
fn lists_leaves_a_hand_written_history_readme_with_no_chapter() {
    let dir = tree();
    let root = dir.path();
    write(root, "docs/history/README.md", "# History\n\nMine.\n");
    repo(root, &["lists"]);
    assert_eq!(read_index(root), "# History\n\nMine.\n");
}
