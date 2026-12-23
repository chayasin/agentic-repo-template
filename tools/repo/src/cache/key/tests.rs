use super::{Inputs, key};
use std::path::{Path, PathBuf};
use std::process::Command;

fn git(root: &Path, args: &[&str]) {
    let ok = Command::new("git")
        .args(args)
        .current_dir(root)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@t")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@t")
        .status()
        .expect("git")
        .success();
    assert!(ok, "git {args:?}");
}

fn inputs(exe: PathBuf, base: &str) -> Inputs {
    Inputs {
        exe,
        args: vec!["all".into(), String::new()],
        env: vec![("REPO_BASE".into(), base.into())],
        commit_index: None,
        date: "2026-01-01".into(),
    }
}

#[test]
fn the_key_follows_the_tree_the_binary_the_settings_the_base_the_branch_and_the_date() {
    let dir = tempfile::tempdir().expect("tempdir");
    let root = dir.path().join("repo");
    std::fs::create_dir_all(root.join("docs/conventions")).expect("dir");
    git(&root, &["init", "-q", "-b", "main"]);
    std::fs::write(root.join(".gitignore"), ".index/\n").expect("ignore");
    std::fs::write(root.join("docs/conventions/settings.yaml"), "a: 1\n").expect("settings");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-q", "-m", "one"]);
    let (one, two) = (dir.path().join("one"), dir.path().join("two"));
    std::fs::write(&one, "binary one").expect("one");
    std::fs::write(&two, "binary two").expect("two");
    let first = key(&root, &inputs(one.clone(), "")).expect("key");
    assert_eq!(key(&root, &inputs(one.clone(), "")), Some(first.clone()));
    assert_ne!(key(&root, &inputs(two, "")), Some(first.clone()));
    assert_ne!(key(&root, &inputs(one.clone(), "abc")), Some(first.clone()));
    let mut later = inputs(one.clone(), "");
    later.date = "2026-01-02".into();
    assert_ne!(key(&root, &later), Some(first.clone()));
    std::fs::write(root.join(".index/scratch"), "ignored").expect("ignored");
    assert_eq!(key(&root, &inputs(one.clone(), "")), Some(first.clone()));
    git(&root, &["switch", "-q", "-c", "other"]);
    assert_ne!(key(&root, &inputs(one.clone(), "")), Some(first.clone()));
    git(&root, &["switch", "-q", "main"]);
    std::fs::write(root.join("docs/conventions/settings.yaml"), "a: 2\n").expect("settings");
    assert_ne!(key(&root, &inputs(one.clone(), "")), Some(first.clone()));
    std::fs::write(root.join("docs/conventions/settings.yaml"), "a: 1\n").expect("settings");
    std::fs::write(root.join("new.md"), "untracked\n").expect("new");
    assert_ne!(key(&root, &inputs(one, "")), Some(first));
}
