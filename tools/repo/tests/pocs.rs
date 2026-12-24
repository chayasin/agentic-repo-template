mod common;

use common::{repo, tree, write};
use std::path::Path;

const CARD: &str = "---\ntask: poc-5\nstate: running\nappetite: 2\nexpires: 2999-01-01\nmeasure: \"It works\"\n---\n# poc-5 — Try a thing\n\n## Question\n\nDoes it work?\n\n## Measure\n\nRun it.\n\n## Appetite\n\nTwo.\n\n## Tried\n\n- [a](attempts/a.md)\n\n## Result\n\nNone.\n\n## Verdict\n\nnone yet\n\n## Rejected ideas\n\nNone.\n";

const FOLDER: &str = "poc/poc-5-try-a-thing";

fn task(root: &Path, id: &str, kind: &str) {
    write(root, "records/tasks/README.md", "# T\n");
    write(
        root,
        &format!("records/tasks/2026/12/{id}-a-task.md"),
        &format!(
            "---\nid: \"{id}\"\nmilestone: M1\nstate: open\ntitle: A task\nkind: {kind}\nopened: 2026-12-01\n---\n# {id} — A task\n"
        ),
    );
}

fn with_card(card: &str) -> tempfile::TempDir {
    let dir = tree();
    let root = dir.path();
    write(
        root,
        "AGENTS.md",
        "# A\n\n| Path | Holds |\n|---|---|\n| `docs/` | docs |\n| `records/` | records |\n| `poc/` | pocs |\n| `src/` | code |\n\n## Rules\n\n1. **One.** x\n",
    );
    task(root, "poc-5", "poc");
    write(root, &format!("{FOLDER}/README.md"), card);
    write(root, &format!("{FOLDER}/attempts/a.md"), "# a\n\nTried.\n");
    write(root, &format!("{FOLDER}/run"), "#!/bin/sh\nexit 0\n");
    write(
        root,
        &format!("{FOLDER}/src/lib.ts"),
        "export const x = 1;\n",
    );
    dir
}

fn lines(out: &str, check: &str) -> Vec<String> {
    out.lines()
        .filter(|l| l.contains(&format!("  {check}  ")) || l.contains(&format!("  {check} warn  ")))
        .map(String::from)
        .collect()
}

#[test]
fn a_fresh_copy_has_no_poc_page_and_a_first_card_brings_it() {
    let dir = tree();
    let root = dir.path();
    repo(root, &["lists"]);
    assert!(!root.join("poc/README.md").exists());
    let dir = with_card(CARD);
    let root = dir.path();
    let (_, before) = repo(root, &["check"]);
    assert!(
        before.contains("poc/README.md  S-8  the generated list is stale"),
        "{before}"
    );
    repo(root, &["lists"]);
    let page = std::fs::read_to_string(root.join("poc/README.md")).expect("page");
    assert!(
        page.contains(
            "| [poc-5](poc-5-try-a-thing/README.md) | running | 2999-01-01 | Does it work? |"
        ),
        "{page}"
    );
    let (_, out) = repo(root, &["check"]);
    assert!(lines(&out, "S-24").is_empty(), "{out}");
    assert!(lines(&out, "S-25").is_empty(), "{out}");
    assert!(
        !lines(&out, "S-8").iter().any(|l| l.starts_with("poc/")),
        "{out}"
    );
    assert!(lines(&out, "S-2").is_empty(), "{out}");
}

fn import_forms() -> Vec<(&'static str, String)> {
    let to = "../poc/poc-5-try-a-thing/src/lib";
    let poc = "../poc/poc-5-try-a-thing";
    vec![
        ("src/a.ts", format!("import {{ x }} from '{to}';\n")),
        ("src/b.ts", format!("import * as m from \"{to}\";\n")),
        ("src/c.tsx", format!("import d from \"{to}\";\n")),
        ("src/d.ts", format!("export {{ x }} from \"{to}\";\n")),
        ("src/e.ts", format!("import {{\n  x,\n}} from \"{to}\";\n")),
        ("src/f.js", format!("import \"{to}\";\n")),
        ("src/g.cjs", format!("const r = require(\"{to}\");\n")),
        ("src/h.mjs", format!("const i = await import(\"{to}\");\n")),
        (
            "src/i.rs",
            format!("#[path = \"{poc}/src/m.rs\"]\nmod m;\n"),
        ),
        (
            "src/j.rs",
            format!("const T: &str = include_str!(\"{poc}/run\");\n"),
        ),
        (
            "src/package.json",
            format!("{{ \"dependencies\": {{ \"m\": \"file:{poc}/src\" }} }}\n"),
        ),
    ]
}

#[test]
fn s25_fails_each_import_form_from_outside_poc_and_none_inside() {
    let dir = with_card(CARD);
    let root = dir.path();
    let files = import_forms();
    for (path, text) in &files {
        write(root, path, text);
    }
    write(
        root,
        &format!("{FOLDER}/src/more.ts"),
        "import { x } from \"./lib\";\n",
    );
    let (_, out) = repo(root, &["check"]);
    let found = lines(&out, "S-25");
    for (path, _) in &files {
        let hit = found.iter().any(|l| l.starts_with(&format!("{path}:")));
        assert!(hit, "{path}\n{out}");
    }
    assert!(
        found.iter().any(|l| l.starts_with("src/e.ts:3  S-25")),
        "{out}"
    );
    assert_eq!(found.len(), files.len(), "{out}");
}

#[test]
fn s25_fails_a_cargo_path_dependency_and_a_patch_into_poc() {
    let dir = with_card(CARD);
    let root = dir.path();
    write(
        root,
        "Cargo.toml",
        "[package]\nname = \"a\"\n\n[dependencies]\nminer = { path = \"poc/poc-5-try-a-thing/src\" }\n\n[patch.crates-io]\nserde = { path = \"poc/poc-5-try-a-thing/serde\" }\n",
    );
    let (_, out) = repo(root, &["check"]);
    let found = lines(&out, "S-25");
    assert!(
        found.iter().any(|l| l.starts_with("Cargo.toml:5  S-25")),
        "{out}"
    );
    assert!(
        found.iter().any(|l| l.starts_with("Cargo.toml:8  S-25")),
        "{out}"
    );
    assert_eq!(found.len(), 2, "{out}");
}

fn found(root: &Path, wants: &[&str]) {
    let (_, out) = repo(root, &["check"]);
    let found = lines(&out, "S-24").join("\n");
    for want in wants {
        assert!(found.contains(want), "{want}\n{found}");
    }
}

#[test]
fn s24_fails_the_sections_the_entries_and_warns_past_expires() {
    let card = CARD
        .replace("2999-01-01", "2000-01-01")
        .replace("## Appetite\n\nTwo.\n\n", "")
        .replace("## Result", "## Verdict first\n\n## Result")
        .replace("## Tried", "## Result\n\nEarly.\n\n## Tried");
    let dir = with_card(&card);
    let root = dir.path();
    std::fs::remove_file(root.join(format!("{FOLDER}/run"))).expect("rm");
    write(root, &format!("{FOLDER}/notes.md"), "# n\n");
    write(root, &format!("{FOLDER}/attempts/first.md"), "# f\n");
    found(
        root,
        &[
            "poc/poc-5-try-a-thing/README.md:1  S-24 warn  still running past expires, 2000-01-01",
            "poc/poc-5-try-a-thing/README.md  S-24  no ## Appetite section",
            "  S-24  ## Result is out of order",
            "poc/poc-5-try-a-thing/README.md  S-24  attempts exist and there is no run",
            "poc/poc-5-try-a-thing/notes.md  S-24  not an entry a POC folder holds",
            "poc/poc-5-try-a-thing/attempts/first.md  S-24  an attempt is attempts/<a>.md",
        ],
    );
}

#[test]
fn s24_fails_a_stray_file_the_task_promotes_and_src_against_code() {
    let dir = with_card(CARD);
    let root = dir.path();
    write(root, "poc/stray.md", "# s\n");
    let dropped = CARD.replace("poc-5", "poc-7").replace("running", "dropped");
    write(root, "poc/poc-7-other-thing/README.md", &dropped);
    let adopted = CARD.replace("poc-5", "poc-8").replace(
        "state: running",
        "state: adopted\ncode: 0123456789012345678901234567890123456789\npromotes: [feat-99]",
    );
    write(root, "poc/poc-8-no-task/README.md", &adopted);
    write(root, "poc/poc-8-no-task/src/a.ts", "export const a = 1;\n");
    found(
        root,
        &[
            "poc/stray.md  S-24  a file at the top of poc/",
            "poc/poc-7-other-thing/README.md  S-24  src/ is gone and code names no commit",
            "poc/poc-8-no-task/README.md:1  S-24  poc-8 is no task",
            "poc/poc-8-no-task/README.md:1  S-24  promotes feat-99, which is no task",
            "poc/poc-8-no-task/README.md  S-24  src/ is still here and code is set",
        ],
    );
    task(root, "poc-8", "feat");
    found(root, &["S-24  poc-8 is a feat task, not a poc task"]);
}

#[test]
fn the_profile_turns_off_file_length_under_poc_only_and_never_a_hard_rule() {
    let dir = with_card(CARD);
    let root = dir.path();
    let long = "export const a = 1;\n".repeat(260);
    write(root, &format!("{FOLDER}/src/long.ts"), &long);
    write(root, "src/long.ts", &long);
    let (_, out) = repo(root, &["check"]);
    let found = lines(&out, "S-17");
    assert!(found.iter().any(|l| l.starts_with("src/long.ts")), "{out}");
    assert!(!found.iter().any(|l| l.starts_with("poc/")), "{out}");
    let path = root.join("docs/conventions/settings.yaml");
    let text = std::fs::read_to_string(&path).expect("settings");
    std::fs::write(
        &path,
        text.replace("off: [S-4, S-12, S-17]", "off: [S-4, S-10, S-17]"),
    )
    .expect("write");
    let (ok, out) = repo(root, &["check"]);
    assert!(!ok, "{out}");
    assert!(
        out.contains("S-18  checkProfiles.poc turns off S-10, a hard rule no path may skip"),
        "{out}"
    );
    let (_, flow) = repo(root, &["flow"]);
    assert!(
        flow.contains("checks poc: S-4, S-17 off under poc/"),
        "{flow}"
    );
}

fn git(root: &Path, args: &[&str]) -> String {
    let out = std::process::Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args([
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.hooksPath=/dev/null",
        ])
        .args(args)
        .env_remove("GIT_DIR")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_WORK_TREE")
        .current_dir(root)
        .output()
        .expect("git");
    assert!(out.status.success(), "git {args:?}");
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

fn committed(root: &Path, message: &str) -> String {
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "--allow-empty", "-m", message]);
    git(root, &["rev-parse", "HEAD"])
}

fn closed_as(root: &Path, code: &str) -> String {
    let state = format!("state: dropped\ncode: \"{code}\"");
    let card = CARD.replace("state: running", &state);
    write(root, &format!("{FOLDER}/README.md"), &card);
    write(root, ".git/MESSAGE", "poc-5 close\n");
    let (_, out) = repo(root, &["check", "--message", ".git/MESSAGE"]);
    assert!(out.contains("structure: "), "{out}");
    lines(&out, "S-24").join("\n")
}

#[test]
fn s24_fails_a_code_that_is_not_a_full_commit_on_main_with_src() {
    let dir = with_card(CARD);
    let root = dir.path();
    git(root, &["init", "-q", "-b", "main"]);
    let good = committed(root, "with src");
    git(root, &["checkout", "-q", "-b", "side"]);
    let side = committed(root, "on a branch only");
    git(root, &["checkout", "-q", "main"]);
    std::fs::remove_dir_all(root.join(format!("{FOLDER}/src"))).expect("rm");
    let bare = committed(root, "src removed");
    assert_eq!(closed_as(root, &good), "");
    let zero = "0123456789012345678901234567890123456789";
    for code in [side.as_str(), &bare, zero, &good[..8], "main", "HEAD~1"] {
        let found = closed_as(root, code);
        assert!(
            found.contains("code is not a full commit on main"),
            "{code}\n{found}"
        );
    }
}
