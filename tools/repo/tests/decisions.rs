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
    let mut command = Command::new(env!("CARGO_BIN_EXE_repo"));
    neutral(command.args(args).current_dir(root))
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

fn project() -> tempfile::TempDir {
    let dir = tree();
    let root = dir.path();
    write(root, ".gitignore", ".index/\n");
    write(root, "docs/adr/README.md", "# Decisions\n\nIntro.\n");
    git(root, &["init", "-q", "-b", "main"]);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "x"]);
    git(root, &["checkout", "-q", "-b", "feature/feat-1-x"]);
    dir
}

fn template() -> tempfile::TempDir {
    let dir = project();
    let root = dir.path();
    let first = git(root, &["rev-list", "--max-parents=0", "HEAD"]);
    let path = "docs/conventions/settings.yaml";
    let settings = read(root, path);
    let line = settings
        .lines()
        .find(|l| l.starts_with("  templateCommit: "))
        .expect("templateCommit");
    let named = format!("  templateCommit: {}", first.trim());
    write(root, path, &settings.replace(line, &named));
    dir
}

fn made(root: &Path, title: &str) -> String {
    let out = run(root, &["adr", title, "--topic", "records"]);
    assert!(out.status.success(), "{}", said(&out));
    said(&out)
        .trim()
        .strip_prefix("wrote ")
        .expect("path")
        .to_owned()
}

fn adr(id: &str, status: &str, extra: &str) -> String {
    format!(
        "---\nid: \"{id}\"\nstatus: \"{status}\"\ndate: \"2026-12-20\"\ntopic: \"records\"\nsummary: \"About {id}\"\nstatus_note: \"\"\n{extra}---\n# {id} — About {id}\n\n- **Status:** {status} · **Date:** 2026-12-20\n\n## Decision\n\nWalrus rules.\n"
    )
}

fn own(root: &Path, n: u32, status: &str, extra: &str) {
    let path = format!("docs/adr/template/tadr-{n}-t.md");
    write(root, &path, &adr(&format!("tadr-{n}"), status, extra));
}

fn checked(root: &Path) -> String {
    said(&run(root, &["check"]))
}

#[test]
fn a_new_project_makes_adr_1_in_its_date_folder_with_decision_first_though_the_template_has_adrs() {
    let dir = project();
    let root = dir.path();
    own(root, 7, "accepted", "");
    let path = made(root, "First");
    assert!(path.starts_with("docs/adr/20"), "{path}");
    assert!(path.ends_with("/adr-1-first.md"), "{path}");
    let text = read(root, &path);
    assert!(text.contains("topic: \"records\""), "{text}");
    let order = "## Decision\n\n## Why\n\n## Consequences\n";
    assert!(text.ends_with(order), "{text}");
    assert!(made(root, "Second").ends_with("/adr-2-second.md"));
}

#[test]
fn the_template_makes_the_next_tadr_in_its_own_folder() {
    let dir = template();
    let root = dir.path();
    own(root, 7, "accepted", "");
    assert_eq!(made(root, "Next"), "docs/adr/template/tadr-8-next.md");
    let list = read(root, "docs/adr/template/README.md");
    assert!(
        list.contains("## Proposed\n\n- [tadr-8](tadr-8-next.md) Next"),
        "{list}"
    );
}

#[test]
fn an_adr_without_a_known_topic_is_refused_with_the_list_and_nothing_is_written() {
    let dir = project();
    let root = dir.path();
    for args in [
        vec!["adr", "X"],
        vec!["adr", "X", "--topic", "nonsense"],
        vec!["adr", "X", "--topic"],
    ] {
        let out = run(root, &args);
        assert!(!out.status.success(), "{args:?}");
        let text = said(&out);
        assert!(
            text.contains("records") || text.contains("needs a value"),
            "{text}"
        );
    }
    assert!(git(root, &["status", "--porcelain"]).is_empty());
}

const MISPLACED: [(&str, &str); 5] = [
    ("docs/adr/adr-1-t.md", "adr-1"),
    ("docs/adr/tadr-1-t.md", "tadr-1"),
    ("docs/adr/template/adr-2-t.md", "adr-2"),
    ("docs/adr/2026/12/tadr-2-t.md", "tadr-2"),
    ("docs/adr/past.md", "adr-3"),
];

#[test]
fn the_check_refuses_an_adr_of_either_word_in_the_wrong_place() {
    let dir = project();
    let root = dir.path();
    for (path, id) in MISPLACED {
        write(root, path, &adr(id, "accepted", ""));
    }
    let out = checked(root);
    for (path, _) in MISPLACED {
        let line = format!("{path}  S-3  not an ADR's place");
        assert!(out.contains(&line), "{path}\n{out}");
    }
}

#[test]
fn the_check_refuses_a_wrong_id_topic_number_or_reference() {
    let dir = project();
    let root = dir.path();
    own(root, 4, "accepted", "");
    let twin = adr("tadr-4", "accepted", "");
    write(root, "docs/adr/template/tadr-4-u.md", &twin);
    let wrong = adr("tadr-5", "accepted", "amends: [\"adr-4\"]\n").replace("records", "nonsense");
    write(root, "docs/adr/2026/12/adr-5-t.md", &wrong);
    let out = checked(root);
    for what in [
        "its id tadr-5 is not its file's, adr-5",
        "its topic \"nonsense\" is not one of",
        "names adr-4, which is no ADR",
    ] {
        let line = format!("docs/adr/2026/12/adr-5-t.md  S-5  {what}");
        assert!(out.contains(&line), "{out}");
    }
    assert!(
        out.contains("tadr-4-u.md  S-5  its number is also"),
        "{out}"
    );
}

#[test]
fn a_projects_adr_amends_a_templates_and_the_template_index_names_it_once_accepted() {
    let dir = project();
    let root = dir.path();
    own(root, 2, "accepted", "");
    let path = "docs/adr/2026/12/adr-1-mine.md";
    let index = "docs/adr/template/README.md";
    let amends = "amends: [\"tadr-2\"]\n";
    write(root, path, &adr("adr-1", "proposed", amends));
    run(root, &["lists"]);
    assert!(
        !read(root, index).contains("amended by"),
        "{}",
        read(root, index)
    );
    write(root, path, &adr("adr-1", "accepted", amends));
    run(root, &["lists"]);
    let list = read(root, index);
    assert!(list.contains("About tadr-2; amended by adr-1"), "{list}");
    let out = checked(root);
    assert!(!out.contains("S-5  "), "{out}");
    let found = said(&run(root, &["find", "walrus"]));
    assert!(found.contains("[accepted, amended by adr-1]"), "{found}");
}

#[test]
fn a_link_to_a_superseded_adr_warns_and_the_index_keeps_it_on_the_past_page() {
    let dir = project();
    let root = dir.path();
    own(root, 1, "superseded", "superseded_by: \"tadr-2\"\n");
    own(root, 2, "accepted", "amends: [\"tadr-1\"]\n");
    own(root, 3, "rejected", "");
    write(
        root,
        "docs/guide.md",
        "# Guide\n*Status: draft.*\n\n[old](adr/template/tadr-1-t.md)\n",
    );
    run(root, &["lists"]);
    let list = read(root, "docs/adr/template/README.md");
    assert!(
        !list.contains("tadr-1-t.md") && !list.contains("tadr-3-t.md"),
        "{list}"
    );
    let past = read(root, "docs/adr/template/past.md");
    assert!(
        past.contains("(superseded by tadr-2)") && past.contains("(rejected)"),
        "{past}"
    );
    let out = checked(root);
    assert!(out.contains("docs/guide.md:4  S-11"), "{out}");
    assert!(!out.contains("past.md:"), "{out}");
}

#[test]
fn find_names_the_status_ranks_the_superseded_below_and_takes_an_old_name() {
    let dir = project();
    let root = dir.path();
    own(root, 1, "superseded", "superseded_by: \"tadr-2\"\n");
    own(root, 2, "accepted", "amends: [\"tadr-1\"]\n");
    own(root, 11, "accepted", "");
    own(root, 12, "accepted", "amends: [\"tadr-11\"]\n");
    let found = said(&run(root, &["find", "walrus"]));
    let at = |name: &str| {
        found
            .find(name)
            .unwrap_or_else(|| panic!("{name}\n{found}"))
    };
    assert!(at("tadr-2-t.md") < at("tadr-1-t.md"), "{found}");
    assert!(found.contains("[superseded by tadr-2]"), "{found}");
    assert!(found.contains("[accepted, amended by tadr-12]"), "{found}");
    for old in ["adr-11", "ADR-0011"] {
        let found = said(&run(root, &["find", old]));
        assert!(found.contains("tadr-11-t.md"), "{old}: {found}");
    }
    write(
        root,
        "docs/adr/2026/12/adr-11-mine.md",
        &adr("adr-11", "accepted", ""),
    );
    let found = said(&run(root, &["find", "adr-11"]));
    assert!(found.contains("adr-11-mine.md"), "{found}");
    assert!(!found.contains("tadr-11-t.md"), "{found}");
}

#[test]
fn find_puts_the_adr_an_id_names_first_however_many_files_mention_it() {
    let dir = project();
    let root = dir.path();
    own(root, 11, "superseded", "superseded_by: \"tadr-12\"\n");
    own(root, 12, "accepted", "amends: [\"tadr-11\"]\n");
    for n in 0..15 {
        let text = "# Note\n*Status: draft.*\n\ntadr-11 tadr-11 adr-11 ADR-0011\n";
        write(root, &format!("docs/note-{n}.md"), text);
    }
    for name in ["tadr-11", "adr-11", "ADR-0011"] {
        let found = said(&run(root, &["find", name]));
        let own = "docs/adr/template/tadr-11-t.md:";
        assert!(found.starts_with(own), "{name}: {found}");
        assert_eq!(found.lines().count(), 10, "{name}: {found}");
        let elsewhere = said(&run(root, &["find", name, "--under", "docs/note"]));
        assert!(!elsewhere.contains(own), "{name}: {elsewhere}");
    }
}

fn many(root: &Path, count: usize) {
    let topics = ["records", "git-review", "code-tools", "how-it-works"];
    for n in 1..=count * 2 {
        let (status, extra) = if n > count {
            ("superseded", "superseded_by: \"adr-1\"\n")
        } else {
            ("accepted", "")
        };
        let day = format!("2026-11-{:02}", 1 + n % 28);
        let text = adr(&format!("adr-{n}"), status, extra)
            .replace("records", topics[n % topics.len()])
            .replace("2026-12-20", &day);
        let path = format!("docs/adr/2026/11/{}/adr-{n}-t.md", &day[8..]);
        write(root, &path, &text);
    }
}

fn generated(folder: &Path) -> Vec<String> {
    let mut pages = Vec::new();
    for entry in fs::read_dir(folder).expect("dir").flatten() {
        let path = entry.path();
        if path.is_dir() {
            pages.extend(generated(&path));
        } else if !entry.file_name().to_string_lossy().starts_with("adr-") {
            pages.push(fs::read_to_string(path).expect("page"));
        }
    }
    pages
}

#[test]
fn an_index_of_150_adrs_keeps_every_generated_page_under_the_limit_and_lists_them_all() {
    let dir = project();
    let root = dir.path();
    many(root, 150);
    run(root, &["lists"]);
    let pages = generated(&root.join("docs/adr"));
    for page in &pages {
        assert!(page.lines().count() <= 150, "{page}");
    }
    for n in [1, 150, 151, 300] {
        let line = format!("- [adr-{n}](2026/11/");
        assert!(pages.iter().any(|p| p.contains(&line)), "{line}");
    }
    let index = read(root, "docs/adr/README.md");
    assert!(index.contains("(topic-records.md)"), "{index}");
    let out = checked(root);
    assert!(!out.contains("S-4  "), "{out}");
}
