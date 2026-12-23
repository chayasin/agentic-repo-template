use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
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

const JUST: &str = r#"#!/bin/sh
if [ "$1" = lists ]; then
    if [ -x ./own-lists.sh ]; then exec ./own-lists.sh; fi
    exec "$REPO_BIN" lists
fi
if [ -n "$STUB_LOG" ]; then echo "$@" >> "$STUB_LOG"; fi
if [ -n "$STUB_SIGNAL" ]; then : > "$STUB_SIGNAL"; fi
waited=0
while [ -n "$STUB_WAIT" ] && [ ! -e "$STUB_WAIT" ] && [ "$waited" -lt 1200 ]; do
    sleep 0.1
    waited=$((waited + 1))
done
if [ -n "$STUB_MOVE" ]; then
    if [ -n "$STUB_FILE" ]; then
        mkdir -p "$(dirname "$STUB_MOVE/$STUB_FILE")"
        echo moved >> "$STUB_MOVE/$STUB_FILE"
        git -C "$STUB_MOVE" add -A
        git -C "$STUB_MOVE" commit -q -m moved
    else
        git -C "$STUB_MOVE" commit -q --allow-empty -m moved
    fi
fi
[ "${STUB_CHECK:-0}" != 0 ] && echo "stub check output: a test failed"
exit "${STUB_CHECK:-0}"
"#;

const FEAT: &str = "---\nname: feat\ndescription: Builds.\nbranchType: feature\nsteps:\n  - { role: builder, gate: just check }\n---\n# feat\n";

pub struct Repo {
    pub dir: TempDir,
    pub root: PathBuf,
}

pub fn write(root: &Path, path: &str, text: &str) {
    let full = root.join(path);
    fs::create_dir_all(full.parent().expect("parent")).expect("mkdir");
    fs::write(full, text).expect("write");
}

fn task(id: &str, title: &str) -> String {
    format!(
        "---\nid: \"{id}\"\nmilestone: \"M1\"\nstate: \"open\"\ntitle: \"{title}\"\nresult: \"\"\nfrom: []\nblocked_by: []\n---\n# {id} — {title}\n\nThe words.\n"
    )
}

fn stub(dir: &Path, name: &str, text: &str) {
    write(dir, name, text);
    let path = dir.join(name);
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("chmod");
}

pub fn git_in(cwd: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(args)
        .envs(NEUTRAL)
        .env_remove("REPO_COMMIT_INDEX")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .current_dir(cwd)
        .output()
        .expect("git");
    assert!(out.status.success(), "git {args:?}");
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

pub fn repo() -> Repo {
    let dir = tempfile::tempdir().expect("tempdir");
    let root = dir.path().join("repo");
    write(&root, "docs/conventions/settings.yaml", &settings());
    write(
        &root,
        "records/tasks/d/0-999/0-99/d-1-add-the-button.md",
        &task("D-1", "Add the button"),
    );
    write(
        &root,
        "records/tasks/d/0-999/0-99/d-2-fix-the-crash.md",
        &task("D-2", "Fix the crash"),
    );
    write(&root, "docs/workflow/kinds/feat.md", FEAT);
    write(&root, "records/requests/README.md", "# Requests\n");
    write(&root, "records/questions/README.md", "# Questions\n");
    write(&root, "records/sessions/README.md", "# Sessions\n");
    write(&root, "docs/status.md", "# Status\n");
    write(&root, ".gitignore", ".index/\n");
    write(&root, "docs/adr/README.md", "# ADRs\n");
    write(&root, "src/app.ts", "export const app = 1;\n");
    stub(&dir.path().join("bin"), "just", JUST);
    fs::copy(env!("CARGO_BIN_EXE_repo"), dir.path().join("bin/repo")).expect("copy");
    let listed = run(&root, &dir.path().join("bin"), &["lists"], &[]);
    assert!(
        listed.status.success(),
        "lists: {:?} {}",
        listed.status,
        String::from_utf8_lossy(&listed.stderr)
    );
    git_in(&root, &["init", "-q", "-b", "main"]);
    git_in(&root, &["add", "-A"]);
    git_in(&root, &["commit", "-q", "-m", "base"]);
    Repo { dir, root }
}

const TEXT_FILE_BUSY: i32 = 26;

pub fn run(cwd: &Path, bin: &Path, args: &[&str], envs: &[(&str, &str)]) -> Output {
    let path = format!(
        "{}:{}",
        bin.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let exe = bin.join("repo");
    for _ in 0..200 {
        let spawned = Command::new(&exe)
            .args(args)
            .envs(NEUTRAL)
            .env_remove("REPO_COMMIT_INDEX")
            .env_remove("GIT_INDEX_FILE")
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env("PATH", &path)
            .env("REPO_BIN", &exe)
            .envs(envs.iter().copied())
            .current_dir(cwd)
            .output();
        match spawned {
            Err(e) if e.raw_os_error() == Some(TEXT_FILE_BUSY) => {
                std::thread::sleep(std::time::Duration::from_millis(25));
            }
            other => return other.expect("run"),
        }
    }
    panic!("{} stayed busy", exe.display());
}

impl Repo {
    pub fn bin(&self) -> PathBuf {
        self.dir.path().join("bin")
    }

    pub fn repo(&self, cwd: &Path, args: &[&str]) -> Result<String, String> {
        self.with_check(cwd, args, "0")
    }

    pub fn with_check(&self, cwd: &Path, args: &[&str], check: &str) -> Result<String, String> {
        self.with_env(cwd, args, &[("STUB_CHECK", check)])
    }

    pub fn with_env(
        &self,
        cwd: &Path,
        args: &[&str],
        envs: &[(&str, &str)],
    ) -> Result<String, String> {
        let out = run(cwd, &self.bin(), args, envs);
        let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
        let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
        if out.status.success() {
            Ok(stdout)
        } else {
            Err(stderr)
        }
    }

    pub fn state(&self, file: &str) -> String {
        let text = fs::read_to_string(self.root.join("records/tasks/d/0-999/0-99").join(file))
            .expect("read");
        text.lines()
            .find_map(|l| l.strip_prefix("state: "))
            .unwrap_or("")
            .trim_matches('"')
            .to_owned()
    }

    pub fn subjects(&self, reference: &str) -> Vec<String> {
        git_in(&self.root, &["log", "--format=%s", reference])
            .lines()
            .map(str::to_owned)
            .collect()
    }

    pub fn approve(&self, id: &str) {
        self.repo(&self.root, &["review", id, "approve", "reads well"])
            .expect("approve");
    }

    pub fn commit_in(&self, path: &Path, file: &str, text: &str) {
        write(path, file, text);
        git_in(path, &["add", "-A"]);
        git_in(path, &["commit", "-q", "-m", "work"]);
    }
}
