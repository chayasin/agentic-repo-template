use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use xxhash_rust::xxh3::Xxh3;

const ENV: [&str; 2] = ["REPO_BASE", "GITHUB_HEAD_REF"];

pub struct Inputs {
    pub exe: PathBuf,
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
    pub commit_index: Option<PathBuf>,
    pub date: String,
}

impl Inputs {
    pub fn from_process(args: &[String]) -> Option<Inputs> {
        Some(Inputs {
            exe: std::env::current_exe().ok()?,
            args: args.to_vec(),
            env: ENV
                .iter()
                .map(|k| ((*k).to_owned(), std::env::var(k).unwrap_or_default()))
                .collect(),
            commit_index: std::env::var_os("REPO_COMMIT_INDEX")
                .filter(|i| !i.is_empty())
                .map(PathBuf::from),
            date: crate::check::today(),
        })
    }
}

fn git(root: &Path, args: &[&str], index: Option<&Path>) -> Option<String> {
    let mut cmd = Command::new("git");
    cmd.args(args)
        .current_dir(root)
        .env_remove("GIT_DIR")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_PREFIX")
        .stdin(Stdio::null())
        .stderr(Stdio::null());
    if let Some(i) = index {
        cmd.env("GIT_INDEX_FILE", i);
    }
    let out = cmd.output().ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

fn file_hash(path: &Path) -> Option<String> {
    let mut file = std::fs::File::open(path).ok()?;
    let mut hasher = Xxh3::new();
    let mut buf = vec![0u8; 1 << 16];
    loop {
        let n = file.read(&mut buf).ok()?;
        if n == 0 {
            return Some(format!("{:032x}", hasher.digest128()));
        }
        hasher.update(&buf[..n]);
    }
}

fn trees(root: &Path, commit_index: Option<&Path>) -> Option<(String, String)> {
    let default = git(
        root,
        &["rev-parse", "--path-format=absolute", "--git-path", "index"],
        None,
    )?;
    let source = commit_index.map_or_else(|| PathBuf::from(default), Path::to_path_buf);
    let folder = root.join(".index");
    std::fs::create_dir_all(&folder).ok()?;
    let scratch = folder.join(format!("check-index-{}", std::process::id()));
    let made = (|| {
        if source.exists() {
            std::fs::copy(&source, &scratch).ok()?;
        }
        let staged = git(root, &["write-tree"], Some(&scratch))?;
        git(root, &["add", "-A"], Some(&scratch))?;
        let working = git(root, &["write-tree"], Some(&scratch))?;
        Some((staged, working))
    })();
    let _ = std::fs::remove_file(&scratch);
    made
}

fn flagged(root: &Path, index: Option<&Path>) -> bool {
    git(root, &["ls-files", "-v"], index).is_none_or(|list| {
        list.lines()
            .filter_map(|l| l.chars().next())
            .any(|tag| tag == 'S' || tag.is_ascii_lowercase())
    })
}

fn main_branch(root: &Path) -> String {
    crate::settings::Settings::read(root).map_or_else(|_| "main".to_owned(), |s| s.branches.main)
}

fn rev(root: &Path, name: &str) -> String {
    git(
        root,
        &["rev-parse", "-q", "--verify", &format!("{name}^{{commit}}")],
        None,
    )
    .unwrap_or_default()
}

pub fn key(root: &Path, inputs: &Inputs) -> Option<String> {
    if flagged(root, None)
        || inputs
            .commit_index
            .as_deref()
            .is_some_and(|i| flagged(root, Some(i)))
    {
        return None;
    }
    let (staged, working) = trees(root, inputs.commit_index.as_deref())?;
    let mut text = vec![
        format!("tool {}", file_hash(&inputs.exe)?),
        format!("staged {staged}"),
        format!("working {working}"),
        format!("head {}", rev(root, "HEAD")),
        format!(
            "branch {}",
            git(root, &["symbolic-ref", "-q", "HEAD"], None).unwrap_or_default()
        ),
        format!("main {}", rev(root, &main_branch(root))),
        format!("date {}", inputs.date),
    ];
    for (name, value) in &inputs.env {
        text.push(format!("env {name}={value}"));
    }
    for arg in &inputs.args {
        let content = std::fs::read(root.join(arg)).unwrap_or_default();
        let content = String::from_utf8_lossy(&content);
        text.push(format!("arg {arg} {} {content}", rev(root, arg)));
    }
    let mut hasher = Xxh3::new();
    hasher.update(text.join("\n").as_bytes());
    Some(format!("{:032x}", hasher.digest128()))
}

#[cfg(test)]
mod tests;
