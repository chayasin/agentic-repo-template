use crate::guard;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn command(cwd: &Path, args: &[&str]) -> Command {
    let mut command = Command::new("git");
    command
        .args(args)
        .current_dir(cwd)
        .env_remove("GIT_DIR")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_PREFIX");
    command
}

pub fn run(cwd: &Path, args: &[&str]) -> Result<String, String> {
    let out = command(cwd, args)
        .output()
        .map_err(|e| format!("git: {e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    if out.status.success() {
        return Ok(stdout);
    }
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_owned();
    let why = if stderr.is_empty() { stdout } else { stderr };
    Err(format!("git {} failed: {why}", args.join(" ")))
}

fn settled(path: &Path) -> Option<PathBuf> {
    let name = path.file_name()?;
    Some(path.parent()?.canonicalize().ok()?.join(name))
}

fn own_index(cwd: &Path) -> Option<std::ffi::OsString> {
    let index = std::env::var_os("REPO_COMMIT_INDEX").filter(|i| !i.is_empty())?;
    let wanted = settled(Path::new(&index))?;
    let inside = ["--git-dir", "--git-common-dir"].iter().any(|flag| {
        let dir = text(cwd, &["rev-parse", "--path-format=absolute", flag]);
        Path::new(&dir)
            .canonicalize()
            .is_ok_and(|dir| wanted.starts_with(dir))
    });
    inside.then_some(index)
}

pub fn staged_names(cwd: &Path) -> Result<String, String> {
    staged(cwd, &["diff", "--cached", "--name-only", "--no-renames"])
}

pub fn staged(cwd: &Path, args: &[&str]) -> Result<String, String> {
    let mut cmd = command(cwd, args);
    if let Some(index) = own_index(cwd) {
        cmd.env("GIT_INDEX_FILE", index);
    }
    let out = cmd.output().map_err(|e| format!("git: {e}"))?;
    if out.status.success() {
        return Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned());
    }
    Err(String::from_utf8_lossy(&out.stderr).trim().to_owned())
}

pub fn untrimmed(cwd: &Path, args: &[&str]) -> Option<String> {
    let out = command(cwd, args).output().ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

pub fn ok(cwd: &Path, args: &[&str]) -> bool {
    command(cwd, args)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

pub fn text(cwd: &Path, args: &[&str]) -> String {
    run(cwd, args).unwrap_or_default()
}

pub fn current_branch(cwd: &Path) -> String {
    text(cwd, &["symbolic-ref", "--quiet", "--short", "HEAD"])
}

pub fn branch_exists(cwd: &Path, name: &str) -> bool {
    ok(
        cwd,
        &[
            "rev-parse",
            "--verify",
            "--quiet",
            &format!("refs/heads/{name}"),
        ],
    )
}

pub fn local_branches(cwd: &Path) -> Result<Vec<String>, String> {
    let out = run(
        cwd,
        &["for-each-ref", "--format=%(refname:short)", "refs/heads"],
    )?;
    Ok(out.lines().map(str::to_owned).collect())
}

pub fn is_clean(cwd: &Path) -> bool {
    text(cwd, &["status", "--porcelain", "--untracked-files=no"]).is_empty()
}

pub fn trees(cwd: &Path) -> Result<Vec<guard::Tree>, String> {
    Ok(guard::trees(&run(
        cwd,
        &["worktree", "list", "--porcelain"],
    )?))
}

pub fn main_tree(cwd: &Path) -> PathBuf {
    trees(cwd)
        .ok()
        .and_then(|t| t.into_iter().next())
        .map_or_else(|| cwd.to_path_buf(), |t| t.path)
}

pub fn tree_of(cwd: &Path, branch: &str) -> Option<PathBuf> {
    trees(cwd)
        .ok()?
        .into_iter()
        .find(|t| t.branch.as_deref() == Some(branch))
        .map(|t| t.path)
}

pub fn worktree_folder(main_root: &Path, pattern: &str, id: &str) -> PathBuf {
    let name = main_root
        .file_name()
        .map_or(String::new(), |n| n.to_string_lossy().into_owned());
    let folder = pattern.replace("{repo}", &name);
    guard::resolved(&main_root.join(folder)).join(id.to_lowercase())
}
