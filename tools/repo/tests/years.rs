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

fn git(root: &Path, args: &[&str]) {
    let ok = std::process::Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(args)
        .current_dir(root)
        .status()
        .expect("git");
    assert!(ok.success(), "{args:?}");
}

#[test]
fn s29_ignores_a_repo_that_is_not_one_sibling_folder() {
    let dir = tree();
    let template = tempfile::tempdir().expect("tempdir");
    write(template.path(), "sub/docs/migrations/0.2.0.md", "# M\n");
    git(&template.path().join("sub"), &["init", "-q"]);
    let name = template
        .path()
        .file_name()
        .and_then(|n| n.to_str())
        .expect("name");
    let commit = "a".repeat(40);
    add_settings(
        dir.path(),
        &format!(
            "template:\n  description: The copy.\n  repo: ../{name}/sub\n  version: 0.1.0\n  commit: {commit}\n  applied: \"2026-12-19\""
        ),
    );
    assert!(lines_of(dir.path(), "S-29 warn").is_empty());
}

fn add_settings(root: &Path, block: &str) {
    let path = root.join("docs/conventions/settings.yaml");
    let old = fs::read_to_string(&path).expect("settings");
    fs::write(path, format!("{old}\n{block}\n")).expect("write");
}

#[test]
fn a_fresh_tree_has_no_chapter_budget_template_or_merge_problem() {
    let dir = tree();
    let (ok, out) = repo(dir.path(), &["check"]);
    assert!(ok, "{out}");
    for check in ["S-27", "S-28", "S-29", "S-30"] {
        assert!(!out.contains(check), "{check}\n{out}");
    }
}

#[test]
fn s30_fails_a_conflict_marker_and_a_rej_file() {
    let dir = tree();
    let root = dir.path();
    let marker = "<".repeat(7);
    write(
        root,
        "docs/guide.md",
        &format!("# Guide\n*Status: draft.*\n{marker} HEAD\nx\n"),
    );
    write(root, "docs/fix.rej", "@@ -1 +1 @@\n");
    let found = lines_of(root, "S-30");
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(found[0].starts_with("docs/fix.rej  S-30"), "{found:?}");
    assert!(found[1].starts_with("docs/guide.md:3  S-30"), "{found:?}");
}

#[test]
fn s30_fails_each_marker_form_and_one_built_to_slip_past() {
    let dir = tree();
    let root = dir.path();
    let base = format!("{} base\n", "|".repeat(7));
    let theirs = format!("x\n{}\n", ">".repeat(7));
    write(root, "docs/base.txt", &base);
    write(root, "docs/theirs.txt", &theirs);
    let mut hidden = vec![0xffu8; 2 << 20];
    hidden.push(b'\n');
    hidden.extend("<".repeat(7).as_bytes());
    hidden.extend(b" HEAD\n");
    fs::write(root.join("docs/blob.bin"), hidden).expect("write");
    let found = lines_of(root, "S-30");
    assert_eq!(found.len(), 3, "{found:?}");
    assert!(found[0].starts_with("docs/base.txt:1  S-30"), "{found:?}");
    assert!(found[1].starts_with("docs/blob.bin:2  S-30"), "{found:?}");
    assert!(found[2].starts_with("docs/theirs.txt:2  S-30"), "{found:?}");
}

#[test]
fn s30_fails_a_commit_through_check_message() {
    let dir = tree();
    let root = dir.path();
    git(root, &["init", "-q", "-b", "main"]);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "first"]);
    write(
        root,
        "docs/guide.md",
        &format!("# Guide\n*Status: draft.*\n{} theirs\n", ">".repeat(7)),
    );
    git(root, &["add", "-A"]);
    write(root, ".index/message.txt", "docs: a change\n");
    let message = root.join(".index/message.txt");
    let message = message.to_str().expect("path");
    let (ok, out) = repo(root, &["check", "--message", message]);
    assert!(!ok, "{out}");
    assert!(
        out.contains("docs/guide.md:3  S-30  a conflict marker"),
        "{out}"
    );
}

#[test]
fn s28_fails_over_the_budget_and_is_off_while_unset() {
    let dir = tree();
    let root = dir.path();
    let agents = fs::read_to_string(root.join("AGENTS.md")).expect("agents");
    write(root, "AGENTS.md", &format!("{agents}{}", "x\n".repeat(600)));
    assert!(lines_of(root, "S-28").is_empty());
    add_settings(
        root,
        "context:\n  description: The budget.\n  budgetBytes: 1024",
    );
    let found = lines_of(root, "S-28");
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].starts_with("AGENTS.md  S-28  "), "{found:?}");
    assert!(
        found[0].contains("over context.budgetBytes 1024"),
        "{found:?}"
    );
}

#[test]
fn s28_counts_an_open_task_with_the_files_every_session_loads() {
    let dir = tree();
    let root = dir.path();
    add_settings(
        root,
        "context:\n  description: The budget.\n  budgetBytes: 2048",
    );
    let task = |id: &str, state: &str| {
        format!(
            "---\nid: \"{id}\"\nkind: \"feat\"\nmilestone: \"M1\"\nstate: \"{state}\"\ntitle: \"T\"\n---\n# {id} — T\n\n{}",
            "y\n".repeat(1100)
        )
    };
    write(
        root,
        "records/tasks/2026/12/feat-7-open.md",
        &task("feat-7", "open"),
    );
    write(
        root,
        "records/tasks/2026/12/feat-8-done.md",
        &task("feat-8", "done"),
    );
    let found = lines_of(root, "S-28");
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].starts_with("records/tasks/2026/12/feat-7-open.md  S-28"),
        "{found:?}"
    );
}

#[test]
fn s29_warns_when_a_sibling_template_has_a_newer_release() {
    let dir = tree();
    let template = tempfile::tempdir().expect("tempdir");
    write(
        template.path(),
        "docs/migrations/0.2.0.md",
        "# Migration to 0.2.0\n",
    );
    let name = template
        .path()
        .file_name()
        .and_then(|n| n.to_str())
        .expect("name");
    let block = |version: &str| {
        format!(
            "template:\n  description: The copy.\n  repo: ../{name}\n  version: {version}\n  commit: {}\n  applied: \"2026-12-19\"",
            "a".repeat(40)
        )
    };
    let settings =
        fs::read_to_string(dir.path().join("docs/conventions/settings.yaml")).expect("read");
    add_settings(dir.path(), &block("0.1.0"));
    assert!(lines_of(dir.path(), "S-29 warn").is_empty());
    git(template.path(), &["init", "-q"]);
    let found = lines_of(dir.path(), "S-29 warn");
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].contains("at 0.1.0, behind its latest release 0.2.0"),
        "{found:?}"
    );
    git(template.path(), &["add", "-A"]);
    git(template.path(), &["commit", "-q", "-m", "r"]);
    git(template.path(), &["tag", "v0.3.0"]);
    let found = lines_of(dir.path(), "S-29 warn").join("\n");
    assert!(found.contains("behind its latest release 0.3.0"), "{found}");
    write(
        dir.path(),
        "docs/conventions/settings.yaml",
        &format!("{settings}\n{}\n", block("0.3.0")),
    );
    assert!(lines_of(dir.path(), "S-29 warn").is_empty());
}

const CHAPTER: &str = "---\nmilestone: M1\nfrom: \"2026-11-30\"\nto: \"2026-12-31\"\nby: retro-5\nends: false\nfrozen: [docs/old.md]\n---\n# 01 — Design\n\n## Built\n- The contracts (design-74).\n\n## Decisions\n- adr-11.\n\n## Lessons\n- lesson-3 kept.\n\n## Numbers\n- 40 tasks done (retro-5).\n";

fn with_chapter() -> tempfile::TempDir {
    let dir = tree();
    let root = dir.path();
    write(
        root,
        "records/tasks/2026/12/retro-5-the-retro.md",
        "---\nid: \"retro-5\"\nkind: \"retro\"\nmilestone: \"M1\"\nstate: \"done\"\ndone: \"2026-12-19\"\ntitle: \"R\"\n---\n# retro-5 — R\n",
    );
    write(
        root,
        "docs/old.md",
        "# Old\n\n*Status: accepted, historical, 2026-11-30.*\n",
    );
    write(root, "docs/history/01-design.md", CHAPTER);
    dir
}

#[test]
fn s27_passes_a_good_chapter_and_its_frozen_doc() {
    let dir = with_chapter();
    assert!(lines_of(dir.path(), "S-27").is_empty());
    let s5 = lines_of(dir.path(), "S-5");
    assert!(s5.is_empty(), "{s5:?}");
}

#[test]
fn s27_fails_a_gap_a_living_frozen_doc_a_missing_section_and_an_item_with_no_id() {
    let dir = with_chapter();
    let root = dir.path();
    let next = CHAPTER
        .replace("from: \"2026-11-30\"", "from: \"2027-01-05\"")
        .replace("to: \"2026-12-31\"", "to: \"2027-01-31\"")
        .replace("docs/old.md", "docs/conventions/settings.yaml")
        .replace("# 01 — Design", "# 03 — Build")
        .replace("## Lessons\n- lesson-3 kept.\n\n", "")
        .replace(" (design-74)", "");
    write(root, "docs/history/03-build.md", &next);
    let found = lines_of(root, "S-27").join("\n");
    for want in [
        "numbered 03, one above the last is 02",
        "a gap or an overlap",
        "is a living doc, never frozen",
        "the sections are not",
        "an item that cites no ID",
    ] {
        assert!(found.contains(want), "{want}\n{found}");
    }
}

#[test]
fn s5_fails_a_historical_doc_no_chapter_freezes() {
    let dir = tree();
    let root = dir.path();
    write(
        root,
        "docs/guide.md",
        "# Guide\n*Status: draft, historical, 2026-12-18, reviewed 2026-12-01.*\n",
    );
    let found = lines_of(root, "S-5").join("\n");
    assert!(
        found.contains("historical, but no chapter freezes it"),
        "{found}"
    );
    assert!(
        found.contains("reviewed 2026-12-01 is before its date 2026-12-18"),
        "{found}"
    );
}

#[test]
fn stale_lists_a_living_doc_naming_a_path_that_is_gone() {
    let dir = tree();
    let root = dir.path();
    write(
        root,
        "docs/conventions/rules.md",
        "# Rules\n\n*Status: accepted, 2026-12-19.*\n\nSee `docs/guide.md`, `docs/gone.md` and `owner/name`.\n",
    );
    write(
        root,
        "docs/old.md",
        "# Old\n\n*Status: draft, 2026-12-19.*\n\n`docs/gone.md`\n",
    );
    let (ok, out) = repo(root, &["stale"]);
    assert!(ok, "{out}");
    assert_eq!(
        out,
        "path\tline\treason\tname\ndocs/conventions/rules.md\t5\tdead name\tdocs/gone.md\n"
    );
}

#[test]
fn the_adr_list_shows_what_is_in_force_by_area_once_an_area_exists() {
    let dir = tree();
    let root = dir.path();
    write(root, "docs/adr/README.md", "# Decisions\n\nIntro.\n");
    let adr = |n: u32, status: &str| {
        format!(
            "---\nid: adr-{n}\ndate: \"2026-12-19\"\nstatus: {status}\nsummary: S{n}\narea: billing\n---\n# adr-{n} — S{n}\n\n*Status: {status}, 2026-12-19.*\n"
        )
    };
    write(root, "docs/adr/2026/12/adr-3-cents.md", &adr(3, "accepted"));
    write(
        root,
        "docs/adr/2026/12/adr-4-floats.md",
        &adr(4, "proposed"),
    );
    repo(root, &["lists"]);
    let list = fs::read_to_string(root.join("docs/adr/README.md")).expect("read");
    assert!(!list.contains("In force by area"), "{list}");
    write(
        root,
        "docs/areas/billing.md",
        "---\nname: billing\ndescription: Invoices.\nowner: alice\nstatus: active\npaths: [docs/]\n---\n# billing\n",
    );
    repo(root, &["lists"]);
    let list = fs::read_to_string(root.join("docs/adr/README.md")).expect("read");
    assert!(list.contains("## In force by area"), "{list}");
    assert!(
        list.contains("| billing | [adr-3](2026/12/adr-3-cents.md) |"),
        "{list}"
    );
}
