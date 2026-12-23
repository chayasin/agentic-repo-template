mod common;

use common::{repo, tree, write};
use std::fs;
use std::path::Path;

const BUILDER: &str = "---\nname: builder\ndescription: Builds one task.\nmodel: sonnet\ntools: [Read, Bash]\nreads: [docs/guide.md]\n---\n# builder\n\n- One rule.\n";

fn with_roles() -> tempfile::TempDir {
    let dir = tree();
    let root = dir.path();
    write(root, "docs/roles/builder.md", BUILDER);
    write(
        root,
        "docs/roles/README.md",
        "# Roles\n\nIntro.\n\n| File | Evidence |\n|---|---|\n| [builder.md](builder.md) | by hand |\n\n## The roles\n\n| Role | Use | Model | Reads first | Reads when it applies |\n|---|---|---|---|---|\n| old | row | x | y | z |\n",
    );
    fs::create_dir_all(root.join(".claude/agents")).expect("mkdir");
    dir
}

fn stale(root: &Path) -> Vec<String> {
    let (_, out) = repo(root, &["check"]);
    out.lines()
        .filter(|l| l.contains("is stale"))
        .map(String::from)
        .collect()
}

fn read(root: &Path, path: &str) -> String {
    fs::read_to_string(root.join(path)).unwrap_or_default()
}

#[test]
fn the_role_table_and_the_agent_files_are_made_once_and_kept() {
    let dir = with_roles();
    let root = dir.path();
    assert_eq!(stale(root).len(), 2, "{:?}", stale(root));
    assert!(repo(root, &["lists"]).1.contains("wrote 2 lists"));
    assert!(repo(root, &["lists"]).1.contains("wrote 0 lists"));
    assert!(stale(root).is_empty(), "{:?}", stale(root));
    let table = read(root, "docs/roles/README.md");
    assert!(
        table.contains(
            "| [builder.md](builder.md) | by hand |\n\n## The roles\n\n*The table is generated"
        ),
        "{table}"
    );
    assert!(table.contains("| [builder](builder.md) | Builds one task. | sonnet | [docs/guide.md](../guide.md) | — |"), "{table}");
    assert!(!table.contains("| old |"), "{table}");
    let agent = read(root, ".claude/agents/builder.md");
    assert!(agent.starts_with("---\nname: builder\ndescription: Builds one task.\nmodel: sonnet\ntools: Read, Bash\n---\nRead your role file, docs/roles/builder.md, then your task.\n"), "{agent}");
}

#[test]
fn a_hand_edit_or_a_changed_role_file_is_stale_until_the_lists_run() {
    let dir = with_roles();
    let root = dir.path();
    repo(root, &["lists"]);
    write(
        root,
        ".claude/agents/builder.md",
        "---\nname: builder\n---\nby hand\n",
    );
    assert_eq!(stale(root).len(), 1, "{:?}", stale(root));
    repo(root, &["lists"]);
    write(
        root,
        "docs/roles/builder.md",
        &BUILDER.replace("sonnet", "opus"),
    );
    write(
        root,
        "docs/roles/judge.md",
        &BUILDER.replace("builder", "judge"),
    );
    assert_eq!(stale(root).len(), 3, "{:?}", stale(root));
    repo(root, &["lists"]);
    assert!(stale(root).is_empty());
    assert!(read(root, ".claude/agents/builder.md").contains("model: opus\n"));
    assert!(read(root, ".claude/agents/judge.md").contains("name: judge\n"));
    assert!(read(root, "docs/roles/README.md").contains("[judge](judge.md)"));
}

#[test]
fn without_an_agents_folder_only_the_table_is_made() {
    let dir = with_roles();
    let root = dir.path();
    fs::remove_dir(root.join(".claude/agents")).expect("rmdir");
    assert!(repo(root, &["lists"]).1.contains("wrote 1 lists"));
    assert!(!root.join(".claude/agents").exists());
}

#[test]
fn a_role_on_the_sessions_model_gets_no_agent_file() {
    let dir = with_roles();
    let root = dir.path();
    let lead = BUILDER
        .replace("builder", "lead")
        .replace("sonnet", "inherit");
    write(root, "docs/roles/lead.md", &lead);
    write(root, ".claude/agents/lead.md", "by hand\n");
    repo(root, &["lists"]);
    assert!(stale(root).is_empty(), "{:?}", stale(root));
    assert!(
        read(root, "docs/roles/README.md")
            .contains("| [lead](lead.md) | Builds one task. | inherit |")
    );
    assert_eq!(read(root, ".claude/agents/lead.md"), "by hand\n");
    assert!(read(root, ".claude/agents/builder.md").contains("name: builder"));
}

fn check(root: &Path) -> (bool, String) {
    repo(root, &["check"])
}

#[test]
fn a_role_file_with_a_broken_header_fails_the_check_and_the_others_still_update() {
    let dir = with_roles();
    let root = dir.path();
    write(root, "docs/roles/broken.md", "# broken\n\nNo header.\n");
    let (_, out) = repo(root, &["lists"]);
    assert!(out.contains("wrote 2 lists"), "{out}");
    assert!(stale(root).is_empty(), "{:?}", stale(root));
    assert!(!read(root, "docs/roles/README.md").contains("[broken]"));
    assert!(!root.join(".claude/agents/broken.md").exists());
    let (ok, out) = check(root);
    let lines: Vec<&str> = out.lines().filter(|l| l.contains("  S-19  ")).collect();
    assert!(!ok, "{out}");
    assert_eq!(
        lines,
        ["docs/roles/broken.md  S-19  the role file does not read: no header"],
        "{out}"
    );
    write(
        root,
        "docs/roles/broken.md",
        &BUILDER.replace("builder", "broken"),
    );
    let (_, out) = check(root);
    assert!(!out.contains("roles/broken.md  S-19"), "{out}");
}

#[test]
fn a_role_whose_name_is_not_its_file_name_fails_the_check() {
    let dir = with_roles();
    let root = dir.path();
    write(root, "docs/roles/judge.md", BUILDER);
    let (ok, out) = check(root);
    assert!(!ok, "{out}");
    assert!(
        out.contains("docs/roles/judge.md  S-19  name builder is not the file's name, judge"),
        "{out}"
    );
    assert!(!out.contains("docs/roles/builder.md  S-19"), "{out}");
}
