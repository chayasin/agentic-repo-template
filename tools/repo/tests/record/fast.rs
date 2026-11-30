use crate::common::write;
use crate::support::*;
use std::fs;
use std::path::Path;
use std::process::Command;

fn just_check(root: &Path) -> String {
    let manifest = std::env::var("CARGO_MANIFEST_DIR").expect("manifest");
    let justfile =
        fs::read_to_string(Path::new(&manifest).join("../../justfile")).expect("justfile");
    write(root, "justfile", &justfile);
    let own = root.join("tools/repo/target/own");
    fs::create_dir_all(&own).expect("own");
    let _ = std::os::unix::fs::symlink(env!("CARGO_BIN_EXE_repo"), own.join("repo"));
    write(root, ".index/msg.txt", "records: x\n");
    let out = Command::new("just")
        .args(["check", "all", ".index/msg.txt"])
        .current_dir(root)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env_remove("REPO_COMMIT_INDEX")
        .output()
        .expect("just");
    format!("{}{}", text(&out.stdout), text(&out.stderr))
}

fn untouched(root: &Path) -> bool {
    Command::new(env!("CARGO_BIN_EXE_repo"))
        .arg("tool-untouched")
        .current_dir(root)
        .env_remove("REPO_COMMIT_INDEX")
        .status()
        .expect("run")
        .success()
}

fn has_just() -> bool {
    Command::new("just").arg("--version").output().is_ok()
}

#[test]
fn a_commit_that_leaves_the_tool_alone_runs_only_the_structure_check() {
    if !has_just() {
        return;
    }
    let dir = records();
    let root = dir.path();
    write(root, "docs/guide2.md", "# Guide two\n");
    git(root, &["add", "docs"]);
    assert!(untouched(root));
    let started = std::time::Instant::now();
    let fast = just_check(root);
    assert!(
        fast.contains("structure:") && !fast.contains("cargo"),
        "{fast}"
    );
    assert!(started.elapsed() < std::time::Duration::from_secs(5));
}

#[test]
fn a_commit_that_touches_the_tool_the_justfile_or_ci_runs_it_all() {
    if !has_just() {
        return;
    }
    for path in ["tools/repo/x.txt", "justfile", ".github/workflows/x.yml"] {
        let dir = records();
        let root = dir.path();
        write(root, "docs/guide2.md", "# Guide two\n");
        write(root, path, "x\n");
        git(root, &["add", "-A"]);
        assert!(!untouched(root), "{path}");
    }
}

#[test]
fn a_rename_out_of_the_tool_counts_as_touching_it() {
    let dir = records();
    let root = dir.path();
    write(root, "tools/repo/x.txt", "some words that stay the same\n");
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "tool"]);
    git(root, &["mv", "tools/repo/x.txt", "docs/x.txt"]);
    assert!(!untouched(root));
}

#[test]
fn a_commit_of_all_judges_the_index_the_commit_will_use() {
    let dir = records();
    let root = dir.path();
    write(root, "tools/repo/x.txt", "one\n");
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "tool"]);
    let verdict = root.join("verdict");
    let hook = format!(
        "#!/bin/sh\ni=\"${{GIT_INDEX_FILE:-}}\"; case \"$i\" in \"\"|/*) ;; *) i=\"$PWD/$i\";; esac\nenv -u GIT_DIR -u GIT_INDEX_FILE -u GIT_WORK_TREE -u GIT_PREFIX REPO_COMMIT_INDEX=\"$i\" {} tool-untouched\necho $? > {}\n",
        env!("CARGO_BIN_EXE_repo"),
        verdict.display()
    );
    write(root, ".git/hooks/commit-msg", &hook);
    let chmod = Command::new("chmod")
        .args(["+x", ".git/hooks/commit-msg"])
        .current_dir(root)
        .status()
        .expect("chmod");
    assert!(chmod.success());
    write(root, "tools/repo/x.txt", "two\n");
    write(root, "docs/guide2.md", "# Guide two\n");
    git(root, &["add", "docs"]);
    git(root, &["commit", "-q", "-a", "-m", "all"]);
    assert_eq!(fs::read_to_string(&verdict).expect("verdict").trim(), "1");
}
