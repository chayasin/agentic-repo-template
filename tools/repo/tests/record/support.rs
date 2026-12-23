use crate::common::{repo, tree, write};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

const NEUTRAL: [(&str, &str); 6] = [
    ("GIT_CONFIG_GLOBAL", "/dev/null"),
    ("GIT_CONFIG_NOSYSTEM", "1"),
    ("GIT_AUTHOR_NAME", "t"),
    ("GIT_AUTHOR_EMAIL", "t@t"),
    ("GIT_COMMITTER_NAME", "t"),
    ("GIT_COMMITTER_EMAIL", "t@t"),
];

pub fn git(root: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(args)
        .envs(NEUTRAL)
        .env_remove("REPO_COMMIT_INDEX")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .current_dir(root)
        .output()
        .expect("git");
    assert!(out.status.success(), "git {args:?}");
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

pub fn run(root: &Path, args: &[&str], stdin: Option<&str>) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_repo"))
        .args(args)
        .envs(NEUTRAL)
        .env_remove("REPO_COMMIT_INDEX")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .current_dir(root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn");
    let mut pipe = child.stdin.take().expect("stdin");
    if let Some(words) = stdin {
        pipe.write_all(words.as_bytes()).expect("write");
    }
    drop(pipe);
    child.wait_with_output().expect("run")
}

pub const BODY: &str = "## Now\n\nWhere it stands.\n\n## Choices\n\n1. **A.** Effect of A.\n2. **B.** Effect of B.\n\n## Recommendation\n\nA, because it is cheaper.\n";

pub fn asked(root: &Path, title: &str) -> String {
    let out = run(root, &["ask", title], Some(BODY));
    assert!(out.status.success(), "ask: {}", text(&out.stderr));
    text(&out.stdout)
}

pub fn refused_ask(root: &Path, title: &str) -> String {
    let out = run(root, &["ask", title], Some(BODY));
    assert!(!out.status.success(), "ask should fail");
    text(&out.stderr)
}

pub fn ok(root: &Path, args: &[&str]) -> String {
    let out = run(root, args, None);
    assert!(out.status.success(), "{args:?}: {}", text(&out.stderr));
    text(&out.stdout)
}

pub fn fails(root: &Path, args: &[&str]) -> String {
    let out = run(root, args, None);
    assert!(!out.status.success(), "{args:?} should fail");
    text(&out.stderr)
}

pub fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

pub fn subject(root: &Path) -> String {
    git(root, &["log", "-1", "--format=%s"])
}

pub fn records() -> tempfile::TempDir {
    let dir = tree();
    let root = dir.path();
    write(root, ".gitignore", ".index/\n");
    write(root, "docs/adr/README.md", "# ADRs\n\nIntro.\n");
    write(root, "records/requests/README.md", "# Requests\n\nIntro.\n");
    write(
        root,
        "records/questions/README.md",
        "# Questions\n\nIntro.\n",
    );
    write(root, "records/tasks/README.md", "# Tasks\n\nIntro.\n");
    write(root, "records/tasks/m1-design.md", "# M1\n\nIntro.\n");
    write(root, "records/tasks/done.md", "# Done\n\nIntro.\n");
    write(root, "records/sessions/README.md", "# Log\n\nIntro.\n");
    write(root, "docs/status.md", "# Status\n\nIntro.\n");
    write(
        root,
        "records/tasks/d/0-999/0-99/d-1-first.md",
        "---\nid: \"D-1\"\nmilestone: \"M1\"\nstate: \"open\"\ntitle: \"First\"\nresult: \"\"\nnext: 1\nfrom: []\nblocked_by: []\n---\n# D-1 — First\n\nThe words.\n",
    );
    assert!(repo(root, &["lists"]).0);
    git(root, &["init", "-q", "-b", "main"]);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "base"]);
    dir
}

pub fn written(out: &str) -> String {
    out.trim()
        .strip_prefix("wrote ")
        .and_then(|rest| rest.split(';').next())
        .expect("wrote")
        .to_owned()
}

pub fn files_in(dir: &Path) -> Vec<std::path::PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(dir).expect("dir").flatten() {
        if entry.path().is_dir() {
            found.extend(files_in(&entry.path()));
        } else {
            found.push(entry.path());
        }
    }
    found.sort();
    found
}

pub fn append_to(path: &Path, text: &str) {
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .expect("open");
    file.write_all(text.as_bytes()).expect("append");
}

pub fn dated(place: &str, name: &str) -> String {
    let out = Command::new("date")
        .args(["-u", "+%Y/%m"])
        .output()
        .expect("date");
    format!("{place}/{}/{name}", text(&out.stdout).trim())
}

pub fn file_named(root: &Path, place: &str, prefix: &str) -> Option<std::path::PathBuf> {
    for entry in std::fs::read_dir(root.join(place)).ok()?.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if entry.path().is_dir() {
            if let Some(found) = file_named(root, &format!("{place}/{name}"), prefix) {
                return Some(found);
            }
        } else if name.starts_with(prefix) {
            return Some(entry.path());
        }
    }
    None
}
