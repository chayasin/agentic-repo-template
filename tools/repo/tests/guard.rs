use std::fs;
use std::path::Path;
use std::process::{Command, Output};

fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(args)
        .current_dir(dir)
        .status()
        .expect("git");
    assert!(status.success(), "git {args:?}");
}

fn manifest_dir() -> String {
    std::env::var("CARGO_MANIFEST_DIR").expect("manifest")
}

fn main_checkout() -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("tempdir");
    let main = dir.path().join("main");
    fs::create_dir_all(main.join("docs/conventions")).expect("mkdir");
    fs::copy(
        Path::new(&manifest_dir()).join("../../docs/conventions/settings.yaml"),
        main.join("docs/conventions/settings.yaml"),
    )
    .expect("settings");
    git(&main, &["init", "-q", "-b", "main"]);
    git(&main, &["add", "-A"]);
    git(&main, &["commit", "-q", "-m", "first"]);
    dir
}

fn guard(root: &Path, path: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_repo"))
        .args(["guard", path])
        .current_dir(root)
        .output()
        .expect("run")
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn the_owner_folder_is_refused_from_any_checkout() {
    let dir = main_checkout();
    let main = dir.path().join("main");
    let out = guard(&main, "human_review/initialize_scope.md");
    assert_eq!(out.status.code(), Some(2));
    assert!(stderr(&out).contains("human_review/"), "{}", stderr(&out));
    let absolute = main.join("human_review/new.md");
    let out = guard(&main, absolute.to_str().expect("utf8"));
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn an_ordinary_path_and_a_path_outside_the_repo_pass() {
    let dir = main_checkout();
    let main = dir.path().join("main");
    assert_eq!(guard(&main, "docs/guide.md").status.code(), Some(0));
    assert_eq!(guard(&main, "/etc/hosts").status.code(), Some(0));
    assert_eq!(
        guard(&main, "docs/../human_review/x").status.code(),
        Some(2)
    );
}

#[test]
fn records_pass_on_main_in_the_main_checkout() {
    let dir = main_checkout();
    let main = dir.path().join("main");
    for path in ["records/tasks/d/0-999/0-99/d-1-x.md", "docs/status.md"] {
        assert_eq!(guard(&main, path).status.code(), Some(0), "{path}");
    }
}

#[test]
fn records_are_refused_in_a_linked_worktree() {
    let dir = main_checkout();
    let main = dir.path().join("main");
    let work = dir.path().join("work");
    git(
        &main,
        &[
            "worktree",
            "add",
            "-q",
            work.to_str().expect("utf8"),
            "-b",
            "x",
        ],
    );
    for path in [
        "records/tasks/d/0-999/0-99/d-1-x.md",
        "records/requests/a.md",
        "docs/status.md",
    ] {
        let out = guard(&work, path);
        assert_eq!(out.status.code(), Some(2), "{path}");
        assert!(stderr(&out).contains("S-14"), "{}", stderr(&out));
    }
    assert_eq!(guard(&work, "docs/guide.md").status.code(), Some(0));
}

#[test]
fn records_are_refused_in_the_main_checkout_off_main() {
    let dir = main_checkout();
    let main = dir.path().join("main");
    git(&main, &["checkout", "-q", "-b", "other"]);
    assert_eq!(guard(&main, "records/tasks/a.md").status.code(), Some(2));
}

#[test]
fn a_path_in_another_checkout_is_judged_by_that_checkout() {
    let dir = main_checkout();
    let main = dir.path().join("main");
    let work = dir.path().join("work");
    git(
        &main,
        &[
            "worktree",
            "add",
            "-q",
            work.to_str().expect("utf8"),
            "-b",
            "x",
        ],
    );
    let owner = main.join("human_review/initialize_scope.md");
    assert_eq!(
        guard(&work, owner.to_str().expect("utf8")).status.code(),
        Some(2)
    );
    let record = main.join("records/tasks/x.md");
    assert_eq!(
        guard(&work, record.to_str().expect("utf8")).status.code(),
        Some(0)
    );
    let theirs = work.join("records/tasks/x.md");
    assert_eq!(
        guard(&main, theirs.to_str().expect("utf8")).status.code(),
        Some(2)
    );
    let outside = dir.path().join("elsewhere/human_review/a.md");
    assert_eq!(
        guard(&work, outside.to_str().expect("utf8")).status.code(),
        Some(0)
    );
}

#[test]
fn case_and_symlinks_cannot_reach_the_owner_folder() {
    let dir = main_checkout();
    let main = dir.path().join("main");
    fs::create_dir_all(main.join("human_review")).expect("mkdir");
    fs::create_dir_all(main.join("docs")).expect("mkdir");
    std::os::unix::fs::symlink("../human_review", main.join("docs/link")).expect("link");
    for path in [
        "Human_Review/initialize_scope.md",
        "HUMAN_REVIEW/new.md",
        "docs/link/new.md",
        "docs/link/../human_review/new.md",
    ] {
        assert_eq!(guard(&main, path).status.code(), Some(2), "{path}");
    }
}

#[test]
fn a_directory_that_is_not_a_repo_is_refused() {
    let dir = tempfile::tempdir().expect("tempdir");
    assert_eq!(guard(dir.path(), "a.md").status.code(), Some(2));
}

fn hook(root: &Path, json: &str) -> Output {
    use std::io::Write;
    let bin = root.join("tools/repo/target/own");
    fs::create_dir_all(&bin).expect("mkdir");
    let link = bin.join("repo");
    if !link.exists() {
        std::os::unix::fs::symlink(env!("CARGO_BIN_EXE_repo"), &link).expect("link");
    }
    let mut child = Command::new("sh")
        .arg(Path::new(&manifest_dir()).join("hooks/guard-edit.sh"))
        .env("CLAUDE_PROJECT_DIR", root)
        .current_dir(root)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("spawn");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(json.as_bytes())
        .expect("write");
    child.wait_with_output().expect("wait")
}

#[test]
fn the_hook_passes_a_multi_line_write_and_refuses_an_escaped_path() {
    let dir = main_checkout();
    let main = dir.path().join("main");
    let multi = r#"{"tool_name":"Write","tool_input":{"file_path":"docs/a.md","content":"one\ntwo\n\"three\""}}"#;
    assert_eq!(hook(&main, multi).status.code(), Some(0));
    let escaped = r#"{"tool_name":"Write","tool_input":{"file_path":"x\"/../human_review/a.md","content":"a\nb"}}"#;
    assert_eq!(hook(&main, escaped).status.code(), Some(2));
    let owner = r#"{"tool_input":{"file_path":"human_review/a.md","content":"a\nb"}}"#;
    assert_eq!(hook(&main, owner).status.code(), Some(2));
}

#[test]
fn a_worktree_nested_inside_the_checkout_is_judged_as_itself() {
    let dir = main_checkout();
    let main = dir.path().join("main");
    let nested = main.join(".claude/worktrees/n");
    git(
        &main,
        &[
            "worktree",
            "add",
            "-q",
            nested.to_str().expect("utf8"),
            "-b",
            "n",
        ],
    );
    for path in [
        ".claude/worktrees/n/human_review/a.md",
        ".claude/worktrees/n/records/tasks/a.md",
    ] {
        assert_eq!(guard(&main, path).status.code(), Some(2), "{path}");
    }
    assert_eq!(
        guard(&main, ".claude/worktrees/n/docs/a.md").status.code(),
        Some(0)
    );
}
