mod common;

use common::{repo, tree, write};
use std::fs;
use std::path::Path;

fn add(root: &Path, name: &str, text: &str) {
    write(root, &format!("docs/{name}"), text);
    let readme = root.join("docs/README.md");
    let old = fs::read_to_string(&readme).expect("readme");
    fs::write(readme, format!("{old}- [{name}]({name})\n")).expect("write");
}

fn doc(title: &str, status: &str, more: &str) -> String {
    format!("# {title}\n\n*Status: {status}.*\n\n{more}\n")
}

fn out(root: &Path) -> (bool, String) {
    repo(root, &["check"])
}

#[test]
fn a_good_tree_passes_with_no_failures_and_no_warnings() {
    let dir = tree();
    let (ok, text) = out(dir.path());
    assert!(ok, "{text}");
    assert!(text.contains("structure: 0 failures, 0 warnings"), "{text}");
}

#[test]
fn s1_s2_s3_fail_a_stray_folder_root_file_empty_folder_and_bad_name() {
    let dir = tree();
    write(dir.path(), "stray/x.md", "# X\n");
    write(dir.path(), "notes.txt", "x");
    fs::create_dir_all(dir.path().join("docs/empty")).expect("mkdir");
    add(dir.path(), "Bad_Name.md", &doc("B", "draft", ""));
    let (ok, text) = out(dir.path());
    assert!(!ok);
    for want in [
        "stray  S-1  a top folder that is not in the AGENTS.md map",
        "notes.txt  S-1  a root file that is not on the settings' list",
        "docs/empty  S-2  a folder that is empty or holds only a README",
        "docs/Bad_Name.md  S-3  a name that breaks the naming rule of its folder",
    ] {
        assert!(text.contains(want), "{want}\n{text}");
    }
}

#[test]
fn s4_fails_over_the_limit_and_only_warns_over_the_aim() {
    let dir = tree();
    add(
        dir.path(),
        "long.md",
        &doc("L", "draft", &"x\n".repeat(110)),
    );
    let (ok, text) = out(dir.path());
    assert!(ok, "{text}");
    assert!(
        text.contains("docs/long.md  S-4 warn  114 lines, over the aim of 100"),
        "{text}"
    );
    add(
        dir.path(),
        "huge.md",
        &doc("H", "draft", &"x\n".repeat(160)),
    );
    let (ok, text) = out(dir.path());
    assert!(!ok);
    assert!(
        text.contains("docs/huge.md  S-4  164 lines, over the limit of 150"),
        "{text}"
    );
}

#[test]
fn s5_fails_a_missing_status_line_and_a_status_its_kind_does_not_allow() {
    let dir = tree();
    add(dir.path(), "a.md", "# A\n\nNo status.\n");
    add(dir.path(), "b.md", &doc("B", "maybe", ""));
    let text = out(dir.path()).1;
    assert!(text.contains("docs/a.md  S-5  no status line"), "{text}");
    assert!(
        text.contains("docs/b.md  S-5  status \"maybe\" is not one its kind allows"),
        "{text}"
    );
}

#[test]
fn s7_fails_a_rule_or_section_number_that_does_not_exist_and_s11_warns_on_a_superseded_link() {
    let dir = tree();
    let more = "[rule 9](../AGENTS.md) and [§4](guide.md) and [rule 2](../AGENTS.md)";
    add(dir.path(), "c.md", &doc("C", "draft", more));
    add(dir.path(), "old.md", &doc("Old", "superseded", ""));
    add(dir.path(), "new.md", &doc("New", "draft", "[old](old.md)"));
    let text = out(dir.path()).1;
    assert!(
        text.contains("docs/c.md:5  S-7  \"rule 9\" is not a rule in AGENTS.md"),
        "{text}"
    );
    assert!(
        text.contains("S-7  \"§4\" is not a numbered heading in docs/guide.md"),
        "{text}"
    );
    assert!(!text.contains("\"rule 2\""), "{text}");
    assert!(
        text.contains("docs/new.md:5  S-11  links docs/old.md, which is superseded"),
        "{text}"
    );
}

fn set_allowed(path: &std::path::Path, text: &str, table: &str) {
    let mut kept = Vec::new();
    let mut inside = false;
    for line in text.lines() {
        if inside && line.starts_with("    ") {
            continue;
        }
        let head = line.trim_end();
        inside = head == "  allowed:";
        kept.push(if inside || head == "  allowed: {}" {
            format!("  {table}")
        } else {
            line.to_string()
        });
    }
    fs::write(path, kept.join("\n") + "\n").expect("write");
}

#[test]
fn s12_fails_an_import_the_table_does_not_allow_and_comments_fail_in_rust() {
    let dir = tree();
    let root = dir.path();
    let path = root.join("docs/conventions/settings.yaml");
    let text = fs::read_to_string(&path).expect("settings");
    let table = "allowed: { apps/a: [], apps/b: [] }";
    set_allowed(&path, &text, table);
    write(
        root,
        "apps/a/src/a.ts",
        "import { x } from \"../../b/src/b\";\n",
    );
    write(root, "apps/b/src/b.ts", "export const x = 1;\n");
    write(
        root,
        "tools/repo/src/c.rs",
        "let a = \"//\";\nlet b = 1; // no\n/* x */\n",
    );
    let text = out(root).1;
    assert!(
        text.contains("apps/a/src/a.ts:1  S-12  apps/a may not import apps/b"),
        "{text}"
    );
    assert!(
        text.contains("tools/repo/src/c.rs:2  comments  // no"),
        "{text}"
    );
    assert!(
        text.contains("tools/repo/src/c.rs:3  comments  /* x */"),
        "{text}"
    );
    assert!(!text.contains("c.rs:1"), "{text}");
}

#[test]
fn comments_fail_in_the_justfile_yaml_and_shell_files_but_not_in_strings() {
    let dir = tree();
    let root = dir.path();
    let path = root.join("justfile");
    let old = fs::read_to_string(&path).unwrap_or_default();
    let more = "a:\n    echo \"# no\" '#' ${#x} {{x # y}} #z\n# top\n";
    fs::write(&path, format!("{old}{more}")).expect("write");
    write(root, "tools/repo/run.sh", "#!/bin/sh\necho 1 # note\n");
    write(root, "tools/repo/ci.yml", "a: \"#fff\"\n# why\nb: 1\n");
    write(root, "tools/repo/ok.yaml", "a: 'x # y'\nb: 2\n");
    let text = out(root).1;
    for want in [
        "tools/repo/run.sh:2  comments  # note",
        "tools/repo/ci.yml:2  comments  # why",
        "justfile:2  comments  #z",
    ] {
        assert!(text.contains(want), "{want}\n{text}");
    }
    assert!(text.contains("justfile:3  comments  # top"), "{text}");
    assert!(!text.contains("run.sh:1"), "{text}");
    assert!(!text.contains("ci.yml:1"), "{text}");
    assert!(!text.contains("ok.yaml:"), "{text}");
}

#[test]
fn s17_fails_a_source_file_over_200_lines_and_a_test_file_over_400() {
    let dir = tree();
    let root = dir.path();
    write(root, "apps/a/src/long.rs", &"let a = 1;\n".repeat(201));
    write(root, "apps/a/src/fine.rs", &"let a = 1;\n".repeat(200));
    write(root, "apps/a/tests/mid.rs", &"let a = 1;\n".repeat(400));
    write(root, "apps/a/tests/long.rs", &"let a = 1;\n".repeat(401));
    write(root, "apps/a/src/tests.rs", &"let a = 1;\n".repeat(401));
    let (ok, text) = out(root);
    assert!(!ok, "{text}");
    for want in [
        "apps/a/src/long.rs  S-17  201 lines, over the limit of 200",
        "apps/a/tests/long.rs  S-17  401 lines, over the limit of 400",
        "apps/a/src/tests.rs  S-17  401 lines, over the limit of 400",
    ] {
        assert!(text.contains(want), "{want}\n{text}");
    }
    assert_eq!(text.matches("S-17").count(), 3, "{text}");
}

#[test]
fn an_exception_with_a_future_date_skips_its_problem() {
    let dir = tree();
    let root = dir.path();
    write(root, "notes.txt", "x");
    let path = root.join("docs/conventions/settings.yaml");
    let text = fs::read_to_string(&path).expect("settings");
    let entry = "list:\n    - { check: S-1, path: notes.txt, reason: test, until: 2999-01-01 }";
    fs::write(&path, text.replace("list: []", entry)).expect("write");
    let (ok, text) = out(root);
    assert!(ok, "{text}");
    assert!(!text.contains("notes.txt"), "{text}");
}

#[test]
fn s13_warns_on_a_retired_word_in_a_live_doc_only() {
    let dir = tree();
    let root = dir.path();
    let path = root.join("docs/conventions/settings.yaml");
    let text = fs::read_to_string(&path).expect("settings");
    let word = "words: [{ word: floating panel, use: pane, by: ADR-1 }]";
    fs::write(&path, text.replacen("words: []", word, 1)).expect("write");
    let pad = "\n".repeat(5);
    let more = format!(
        "{pad}The floating panel grows.\nIt was \"the floating panel\".\n```\nfloating panel\n```"
    );
    add(root, "d.md", &doc("D", "draft, no floating panel", &more));
    write(
        root,
        "records/README.md",
        "# R\n\n- [questions/](questions/README.md)\n",
    );
    write(
        root,
        "records/questions/README.md",
        "# Q\n\n- [notes.md](notes.md)\n",
    );
    write(
        root,
        "records/questions/notes.md",
        &format!("# N\n{pad}\n\n\nfloating panel\n"),
    );
    repo(root, &["lists"]);
    let (ok, text) = out(root);
    assert!(ok, "{text}");
    assert!(
        text.contains("docs/d.md:10  S-13  \"floating panel\" was retired by ADR-1; say \"pane\""),
        "{text}"
    );
    assert_eq!(text.matches("S-13").count(), 1, "{text}");
    assert!(text.contains("1 warnings"), "{text}");
}

#[test]
fn s3_fails_the_old_flat_request_and_session_names() {
    let dir = tree();
    write(dir.path(), "records/requests/2026-11-30-first.md", "# R\n");
    write(dir.path(), "records/sessions/2026-11/x.md", "# S\n");
    write(
        dir.path(),
        "records/sessions/2026/11/2026-11-30-second.md",
        "# S\n",
    );
    let (ok, text) = out(dir.path());
    assert!(!ok);
    for want in ["2026-11-30-first.md", "2026-11/", "2026-11-30-second.md"] {
        assert!(
            text.contains(want) && text.contains("S-3"),
            "{want}: {text}"
        );
    }
}

#[test]
fn s1_skips_files_and_folders_git_ignores() {
    let dir = tree();
    let root = dir.path();
    write(root, ".gitignore", ".DS_Store\nscratch/\n");
    write(root, ".DS_Store", "x");
    write(root, "scratch/x.md", "# X\n");
    let init = std::process::Command::new("git")
        .args(["init", "-q", "-b", "main"])
        .current_dir(root)
        .status()
        .expect("git");
    assert!(init.success());
    let (ok, text) = out(root);
    assert!(ok, "{text}");
    assert!(
        !text.contains(".DS_Store") && !text.contains("scratch"),
        "{text}"
    );
}
