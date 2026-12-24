use crate::common::{repo, write};
use crate::support::*;
use std::fs;
use std::path::Path;

fn opened(root: &Path, args: &[&str]) -> String {
    written(&ok(root, args))
}

fn retro_and_feature(root: &Path) {
    for (kind, title) in [("retro", "Retro: a goal ended"), ("feat", "Build")] {
        opened(root, &["task", "M1", title, "--kind", kind]);
    }
    ok(root, &["done", "retro-2", "two themes"]);
}

fn kinds(root: &Path) {
    for name in ["retro", "feat"] {
        let text = format!(
            "---\nname: {name}\ndescription: A kind.\nsteps:\n  - {{ role: builder, gate: just check }}\n---\n# {name}\n"
        );
        write(root, &format!("docs/workflow/kinds/{name}.md"), &text);
    }
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "kinds"]);
}

fn seeded() -> tempfile::TempDir {
    let dir = records();
    kinds(dir.path());
    retro_and_feature(dir.path());
    dir
}

#[test]
fn a_task_opened_from_a_retro_passes_the_check_and_shows_in_adapted_once_done() {
    let dir = seeded();
    let root = dir.path();
    let path = opened(root, &["task", "M1", "A line", "--from", "retro-2"]);
    let file = fs::read_to_string(root.join(&path)).expect("read");
    assert!(file.contains("\nfrom: [\"retro-2\"]\n"), "{file}");
    let status = || fs::read_to_string(root.join("docs/status.md")).expect("status");
    assert!(
        status().contains("**Adapted:** since retro-2: nothing"),
        "{}",
        status()
    );
    ok(root, &["done", "feat-4", "the line"]);
    assert!(
        status().contains("since retro-2: feat-4 A line"),
        "{}",
        status()
    );
    let (_, out) = repo(root, &["check"]);
    assert!(!out.contains("from names"), "{out}");
    let (found, context) = repo(root, &["context", "feat-4"]);
    assert!(found, "{context}");
    let block = "## retro-2\nRetro: a goal ended\nrecords/tasks/";
    assert!(context.contains(block), "{context}");
}

#[test]
fn from_refuses_another_kind_no_task_and_no_message() {
    let dir = seeded();
    let root = dir.path();
    let before = subject(root);
    let open = |from: &str| fails(root, &["task", "M1", "x", "--from", from]);
    assert!(open("feat-3").contains("feat-3 is not a retro task"));
    assert!(open("retro-99").contains("no task retro-99"));
    assert!(open("msg-20261130-4").contains("no owner's message msg-20261130-4"));
    let mixed = ["task", "M1", "x", "--from", "retro-2", "--from", "D-1"];
    assert!(fails(root, &mixed).contains("is not a retro task"));
    assert_eq!(subject(root), before);
    assert_eq!(git(root, &["status", "--porcelain", "-uall"]), "");
}

#[test]
fn the_check_refuses_a_hand_written_from_of_another_kind_or_of_no_task() {
    let dir = seeded();
    let root = dir.path();
    let path = opened(root, &["task", "M1", "A line", "--from", "retro-2"]);
    let file = fs::read_to_string(root.join(&path)).expect("read");
    let typed = "from: [\"feat-3\", \"retro-99\", \"retro-2\", \"msg-20261130-4\"]";
    write(root, &path, &file.replace("from: [\"retro-2\"]", typed));
    let (passed, out) = repo(root, &["check"]);
    assert!(!passed, "{out}");
    assert!(
        out.contains("S-5  from names feat-3, of kind feat"),
        "{out}"
    );
    assert!(
        out.contains("S-5  from names retro-99, which is no task"),
        "{out}"
    );
    assert!(
        out.contains("S-5  from names msg-20261130-4, which is no message on record"),
        "{out}"
    );
    assert_eq!(out.matches("from names").count(), 3, "{out}");
}

#[test]
fn a_retro_is_refused_as_a_goal_by_parent_and_by_task_and_nothing_is_written() {
    let dir = seeded();
    let root = dir.path();
    let before = (subject(root), git(root, &["rev-parse", "HEAD"]));
    let child = ["task", "M1", "x", "--parent", "retro-2"];
    assert!(fails(root, &child).contains("a retro never becomes a goal"));
    let moved = ["parent", "retro-2", "feat-3"];
    assert!(fails(root, &moved).contains("a retro never becomes a goal"));
    assert_eq!((subject(root), git(root, &["rev-parse", "HEAD"])), before);
    assert_eq!(git(root, &["status", "--porcelain", "-uall"]), "");
}

fn asked_once(root: &Path) -> String {
    let out = run(root, &["request"], Some("Add a line.\n"));
    assert!(out.status.success(), "{}", text(&out.stderr));
    let dir = root.join("records/requests");
    let found = walk(&dir);
    let start = found.find("## msg-").expect("heading") + 3;
    found[start..].split(' ').next().expect("id").to_owned()
}

fn walk(dir: &Path) -> String {
    let mut all = String::new();
    for entry in fs::read_dir(dir).expect("dir").flatten() {
        let path = entry.path();
        if path.is_dir() {
            all.push_str(&walk(&path));
        } else {
            all.push_str(&fs::read_to_string(path).expect("read"));
        }
    }
    all
}

#[test]
fn from_given_twice_with_one_id_writes_it_once_under_either_prefix() {
    let dir = seeded();
    let root = dir.path();
    let id = asked_once(root);
    let old = id.replacen("msg-", "R-", 1);
    let mut args = vec!["task", "M1", "A line", "--from", "retro-2", "--from", &id];
    args.extend(["--from", "retro-2", "--from", &old]);
    let path = opened(root, &args);
    let file = fs::read_to_string(root.join(&path)).expect("read");
    let once = format!("\nfrom: [\"retro-2\",\"{id}\"]\n");
    assert!(file.contains(&once), "{file}");
    let (_, out) = repo(root, &["check"]);
    assert!(!out.contains("from names"), "{out}");
}

fn checked(root: &Path, path: &str, file: &str, from: &str) -> (bool, String) {
    let typed = format!("from: {from}");
    write(root, path, &file.replace("from: [\"retro-2\"]", &typed));
    git(root, &["add", "-A"]);
    write(root, ".index/message.txt", "records: a hand edit\n");
    repo(root, &["check", "--message", ".index/message.txt"])
}

#[test]
fn the_commit_check_refuses_every_from_that_is_no_id_on_record() {
    let dir = seeded();
    let root = dir.path();
    let path = opened(root, &["task", "M1", "A line", "--from", "retro-2"]);
    let file = fs::read_to_string(root.join(&path)).expect("read");
    for bad in [
        "[banana]",
        "[retro-0130]",
        "banana",
        "[\"\"]",
        "[null]",
        "[7]",
        "[[retro-2]]",
        "{id: retro-2}",
        "[msg-20261130-4]",
        "[R-20261130-4]",
        "[msg-20261130-04]",
        "[2026-11-30-continue-2]",
        "[\"retro-2 \"]",
    ] {
        let (passed, out) = checked(root, &path, &file, bad);
        assert!(!passed && out.contains("S-5  from names"), "{bad}: {out}");
    }
}

#[test]
fn the_commit_check_passes_old_forms_of_from() {
    let dir = seeded();
    let root = dir.path();
    let id = asked_once(root);
    let path = opened(root, &["task", "M1", "A line", "--from", "retro-2"]);
    let file = fs::read_to_string(root.join(&path)).expect("read");
    let moved = file.replace("\nfrom: ", "\nalias: \"D-3\"\nfrom: ");
    let old = id.replacen("msg-", "R-", 1);
    let good = format!("[\"{old}\", \"{id}\", \"2026-11-30-continue-2\", \"retro-2\"]");
    let (_, out) = checked(root, &path, &moved, &good);
    assert!(!out.contains("from names"), "{out}");
}
