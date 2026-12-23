use std::fs;
use std::path::Path;
use std::process::Command;
use tempfile::TempDir;

fn settings() -> String {
    let manifest = std::env::var("CARGO_MANIFEST_DIR").expect("manifest");
    std::fs::read_to_string(
        std::path::Path::new(&manifest).join("../../docs/conventions/settings.yaml"),
    )
    .expect("settings")
}

const NEUTRAL: [(&str, &str); 6] = [
    ("GIT_CONFIG_GLOBAL", "/dev/null"),
    ("GIT_CONFIG_NOSYSTEM", "1"),
    ("GIT_AUTHOR_NAME", "t"),
    ("GIT_AUTHOR_EMAIL", "t@t"),
    ("GIT_COMMITTER_NAME", "t"),
    ("GIT_COMMITTER_EMAIL", "t@t"),
];

pub const AGENTS: &str = "# A\n\n## Rules\n\n1. **One.** a\n2. **Two.** b\n";

pub fn write(root: &Path, path: &str, text: &str) {
    let full = root.join(path);
    fs::create_dir_all(full.parent().expect("parent")).expect("mkdir");
    fs::write(full, text).expect("write");
}

pub fn git(root: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(args)
        .envs(NEUTRAL)
        .env_remove("REPO_COMMIT_INDEX")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .current_dir(root)
        .status()
        .expect("git");
    assert!(status.success(), "git {args:?}");
}

pub fn commit(root: &Path, message: &str) {
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", message]);
}

pub fn without_places(settings: &str) -> String {
    let from = settings.find("places:").expect("places");
    let to = settings.find("\nnames:").expect("names");
    format!("{}{}", &settings[..from], &settings[to + 1..])
}

pub fn old_settings() -> String {
    settings()
        .replace(
            "requests: records/requests/",
            "requests: docs/owner-requests/",
        )
        .replace("tasks: records/tasks/", "tasks: tasks/")
}

pub fn new_settings() -> String {
    settings()
}

pub fn committed(settings: &str, files: &[(&str, &str)]) -> TempDir {
    let dir = tempfile::tempdir().expect("tempdir");
    let root = dir.path();
    write(root, "docs/conventions/settings.yaml", settings);
    write(root, ".gitignore", ".index/\n");
    write(root, "AGENTS.md", AGENTS);
    write(root, "human_review/note.md", "mine\n");
    write(root, "docs/adr/0001-one-thing.md", "adr\n");
    for (path, text) in files {
        write(root, path, text);
    }
    git(root, &["init", "-q", "-b", "main"]);
    commit(root, "base");
    dir
}

pub fn check(root: &Path, message: Option<&str>, head_ref: Option<&str>) -> Vec<String> {
    lines_of(
        root,
        message,
        head_ref,
        &["  S-9  ", "  S-10  ", "  S-14  "],
    )
}

pub fn lines_of(
    root: &Path,
    message: Option<&str>,
    head_ref: Option<&str>,
    checks: &[&str],
) -> Vec<String> {
    let mut command = Command::new(env!("CARGO_BIN_EXE_repo"));
    command.arg("check").envs(NEUTRAL).current_dir(root);
    for name in [
        "REPO_COMMIT_INDEX",
        "GIT_INDEX_FILE",
        "GIT_DIR",
        "GIT_WORK_TREE",
    ] {
        command.env_remove(name);
    }
    if let Some(text) = message {
        write(root, ".index/message.txt", text);
        command
            .arg("--message")
            .arg(root.join(".index/message.txt"));
    }
    if let Some(name) = head_ref {
        command.env("GITHUB_HEAD_REF", name);
    }
    let out = command.output().expect("run");
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    text.lines()
        .filter(|l| checks.iter().any(|c| l.contains(c)))
        .map(str::to_owned)
        .collect()
}

pub fn all_lines(root: &Path) -> Vec<String> {
    let out = Command::new(env!("CARGO_BIN_EXE_repo"))
        .arg("check")
        .envs(NEUTRAL)
        .env_remove("REPO_COMMIT_INDEX")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .current_dir(root)
        .output()
        .expect("run");
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(str::to_string)
        .collect()
}
