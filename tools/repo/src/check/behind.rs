use super::{Problem, Repo};
use crate::settings::SETTINGS_PATH;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

type Version = (u64, u64, u64);

fn version(text: &str) -> Option<Version> {
    let mut parts = text.trim().trim_start_matches('v').split('.');
    let mut next = || parts.next()?.parse::<u64>().ok();
    let found = (next()?, next()?, next()?);
    parts.next().is_none().then_some(found)
}

fn shown((a, b, c): Version) -> String {
    format!("{a}.{b}.{c}")
}

fn main_checkout(root: &Path) -> PathBuf {
    let out = Command::new("git")
        .args(["rev-parse", "--path-format=absolute", "--git-common-dir"])
        .current_dir(root)
        .stderr(Stdio::null())
        .output();
    let common = out
        .ok()
        .filter(|o| o.status.success())
        .map(|o| PathBuf::from(String::from_utf8_lossy(&o.stdout).trim()));
    match common {
        Some(dir) if dir.ends_with(".git") => dir.parent().map_or(dir.clone(), Path::to_path_buf),
        _ => root.to_path_buf(),
    }
}

fn tags(folder: &Path) -> Vec<String> {
    let out = Command::new("git")
        .args(["tag", "--list", "v*"])
        .current_dir(folder)
        .env_remove("GIT_DIR")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_WORK_TREE")
        .stderr(Stdio::null())
        .output();
    let text = out.ok().filter(|o| o.status.success());
    text.map(|o| {
        String::from_utf8_lossy(&o.stdout)
            .lines()
            .map(str::to_owned)
            .collect()
    })
    .unwrap_or_default()
}

fn migrations(folder: &Path) -> Vec<String> {
    let entries = std::fs::read_dir(folder.join("docs/migrations"))
        .into_iter()
        .flatten();
    entries
        .flatten()
        .filter_map(|e| {
            e.file_name()
                .to_str()?
                .strip_suffix(".md")
                .map(str::to_owned)
        })
        .collect()
}

fn sibling(repo: &str) -> Option<&str> {
    let name = repo.strip_prefix("../")?;
    let fits = !matches!(name, "" | "." | "..") && !name.contains(['/', '\\']);
    fits.then_some(name)
}

pub fn latest(folder: &Path) -> Option<Version> {
    let mut found = tags(folder);
    found.extend(migrations(folder));
    found.iter().filter_map(|t| version(t)).max()
}

pub fn check(repo: &Repo) -> Vec<Problem> {
    let Some(template) = &repo.settings.years.template else {
        return Vec::new();
    };
    let Some(name) = sibling(&template.repo) else {
        return Vec::new();
    };
    let folder = main_checkout(repo.root).join("..").join(name);
    if !folder.join(".git").exists() {
        return Vec::new();
    }
    let (Some(have), Some(newest)) = (version(&template.version), latest(&folder)) else {
        return Vec::new();
    };
    if newest <= have {
        return Vec::new();
    }
    vec![Problem {
        path: SETTINGS_PATH.into(),
        line: 0,
        check: "S-29 warn",
        message: format!(
            "the template {} is at {}, behind its latest release {}: an upgrade task takes one version at a time",
            template.repo,
            shown(have),
            shown(newest)
        ),
    }]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_version_has_three_numbers_and_an_optional_v() {
        assert_eq!(version("v0.2.10"), Some((0, 2, 10)));
        assert_eq!(version("1.0.0"), Some((1, 0, 0)));
        assert_eq!(version("0.2"), None);
        assert_eq!(version("0.2.0-rc.1"), None);
        assert!(version("0.10.0") > version("0.9.9"));
    }

    #[test]
    fn a_sibling_is_one_name_after_the_parent_folder() {
        assert_eq!(sibling("../tpl"), Some("tpl"));
        assert_eq!(sibling("../.tmp1"), Some(".tmp1"));
        for bad in ["../a/b", "../..", "../.", "../", "tpl", "https://x/y"] {
            assert_eq!(sibling(bad), None, "{bad}");
        }
    }
}
