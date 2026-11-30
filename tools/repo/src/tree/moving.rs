use super::links::{Remap, Rewrite, rewrite_links};
use crate::settings::{SETTINGS_PATH, Settings};
use crate::walk;
use regex::Regex;
use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

pub fn editable(root: &Path, settings: &Settings) -> Vec<String> {
    walk::walk(root, &settings.skipped_folders.names)
        .files
        .into_iter()
        .map(|f| f.path)
        .filter(|p| p.ends_with(".md") && !settings.is_owner(p))
        .collect()
}

fn is_request(settings: &Settings, path: &str) -> bool {
    let folder = format!("{}/", settings.places.requests.trim_end_matches('/'));
    let name = path
        .strip_prefix(&folder)
        .and_then(|r| r.rsplit('/').next());
    name.is_some_and(|n| {
        let year: Vec<char> = n.chars().take(5).collect();
        year.len() == 5 && year[..4].iter().all(char::is_ascii_digit) && year[4] == '-'
    })
}

pub fn relinked(settings: &Settings, path: &str, text: &str, job: &Rewrite) -> String {
    if !is_request(settings, path) {
        return rewrite_links(text, job);
    }
    let header = text
        .strip_prefix("---\n")
        .and_then(|rest| rest.find("\n---\n").map(|end| 4 + end + 5))
        .unwrap_or(0);
    let (head, body) = text.split_at(header.min(text.len()));
    format!("{}{body}", rewrite_links(head, job))
}

pub(super) fn rename(root: &Path, from: &str, to: &str) -> Result<(), String> {
    let target = root.join(to);
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let moved = Command::new("git")
        .args(["mv", from, to])
        .current_dir(root)
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success());
    if moved {
        Ok(())
    } else {
        Err(format!("git mv {from} {to} failed"))
    }
}

fn boundary(text: &str, at: usize, len: usize, path: bool) -> bool {
    let before = text[..at].chars().next_back();
    let after = text[at + len..].chars().next();
    let opens = before.is_none_or(|c| c.is_whitespace() || "[,\"':".contains(c));
    let closes = if path {
        after.is_none_or(|c| c == '/' || c.is_whitespace() || "],\"'".contains(c))
    } else {
        after == Some('/')
    };
    opens && closes
}

pub fn moved_settings(text: &str, from: &str, to: &str) -> String {
    let path = from.contains('/') || from.contains('.');
    let mut out = String::new();
    let mut last = 0;
    for (at, found) in text.match_indices(from) {
        if at >= last && boundary(text, at, found.len(), path) {
            out.push_str(&text[last..at]);
            out.push_str(to);
            last = at + found.len();
        }
    }
    out.push_str(&text[last..]);
    if path {
        return out;
    }
    let key = Regex::new(&format!(r"(?m)^(\s*[\w-]+:\s+){}\s*$", regex::escape(from))).expect("re");
    key.replace_all(&out, |c: &regex::Captures| format!("{}{to}", &c[1]))
        .into_owned()
}

pub fn moved(path: &str, from: &str, to: &str) -> String {
    if path == from {
        to.into()
    } else if let Some(rest) = path.strip_prefix(&format!("{from}/")) {
        format!("{to}/{rest}")
    } else {
        path.into()
    }
}

fn tracked(root: &Path, path: &str) -> bool {
    Command::new("git")
        .args(["ls-files", "--error-unmatch", "--", path])
        .current_dir(root)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

fn refuse(root: &Path, from: &str, to: &str) -> Result<(), String> {
    if !root.join(from).exists() {
        return Err(format!("{from}: no such path"));
    }
    if root.join(to).exists() {
        return Err(format!("{to}: already exists"));
    }
    if !tracked(root, from) {
        return Err(format!("{from}: not tracked by git; git add it first"));
    }
    Ok(())
}

pub fn move_path(root: &Path, from: &str, to: &str) -> Result<Vec<String>, String> {
    refuse(root, from, to)?;
    let settings = Settings::read(root)?;
    let remap: Remap = &|path, anchor| (moved(path, from, to), anchor.into());
    let mut edits = Vec::new();
    for path in editable(root, &settings) {
        let before = fs::read_to_string(root.join(&path)).map_err(|e| format!("{path}: {e}"))?;
        let job = Rewrite {
            from: &path,
            to: &moved(&path, from, to),
            remap,
            rename_text: true,
        };
        let text = relinked(&settings, &path, &before, &job);
        edits.push((moved(&path, from, to), before, text));
    }
    rename(root, from, to)?;
    for (path, _, text) in &edits {
        fs::write(root.join(path), text).map_err(|e| format!("{path}: {e}"))?;
    }
    let file = root.join(SETTINGS_PATH);
    let current = fs::read_to_string(&file).map_err(|e| e.to_string())?;
    fs::write(&file, moved_settings(&current, from, to)).map_err(|e| e.to_string())?;
    Ok(edits
        .into_iter()
        .filter(|(_, before, text)| before != text)
        .map(|(path, _, _)| path)
        .collect())
}

#[cfg(test)]
mod tests {
    use super::moved_settings;

    #[test]
    fn a_path_in_the_settings_moves_but_the_same_word_in_a_sentence_does_not() {
        let text = [
            "  description: the list in tasks/ that shows its open tasks, and the order; tasks, too",
            "  tasks: tasks/",
            "  folders: [tasks/, docs/x/]",
            "  exemptPaths: [docs/a.md, tasks/d-16-the-stack.md]",
            "  bare: tasks",
            "  other: docs/tasks/",
            "  status: docs/status.md",
        ]
        .join("\n");
        let want = [
            "  description: the list in records/tasks/ that shows its open tasks, and the order; tasks, too",
            "  tasks: records/tasks/",
            "  folders: [records/tasks/, docs/x/]",
            "  exemptPaths: [docs/a.md, records/tasks/d-16-the-stack.md]",
            "  bare: records/tasks",
            "  other: docs/tasks/",
            "  status: docs/status.md",
        ]
        .join("\n");
        assert_eq!(moved_settings(&text, "tasks", "records/tasks"), want);
        assert!(
            moved_settings(&text, "docs/status.md", "docs/now.md").contains("status: docs/now.md")
        );
    }
}
