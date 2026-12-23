use super::items::{Item, Source};
use super::{land_lines, verdict};
use std::collections::HashMap;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

const NOTES: &str = "refs/notes/review";

fn git(root: &Path, args: &[&str]) -> String {
    crate::branch::git::untrimmed(root, args).unwrap_or_default()
}

pub fn refs(root: &Path, main: &str) -> String {
    let branch = format!("refs/heads/{main}");
    git(
        root,
        &["for-each-ref", "--format=%(objectname)", NOTES, &branch],
    )
}

fn blobs(root: &Path, ids: &[&str]) -> Vec<String> {
    let spawned = Command::new("git")
        .args(["cat-file", "--batch"])
        .current_dir(root)
        .env_remove("GIT_DIR")
        .env_remove("GIT_INDEX_FILE")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn();
    let Ok(mut child) = spawned else {
        return Vec::new();
    };
    if let Some(mut input) = child.stdin.take() {
        let _ = input.write_all(format!("{}\n", ids.join("\n")).as_bytes());
    }
    let Ok(out) = child.wait_with_output() else {
        return Vec::new();
    };
    split_batch(&out.stdout)
}

fn split_batch(mut bytes: &[u8]) -> Vec<String> {
    let mut found = Vec::new();
    while let Some(end) = bytes.iter().position(|b| *b == b'\n') {
        let head = String::from_utf8_lossy(&bytes[..end]).into_owned();
        if head.ends_with(" missing") {
            found.push(String::new());
            bytes = &bytes[end + 1..];
            continue;
        }
        let size: usize = head
            .rsplit(' ')
            .next()
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);
        let start = end + 1;
        let stop = (start + size).min(bytes.len());
        found.push(String::from_utf8_lossy(&bytes[start..stop]).into_owned());
        bytes = &bytes[(stop + 1).min(bytes.len())..];
    }
    found
}

fn written(root: &Path) -> HashMap<String, String> {
    let log = git(root, &["log", "--format=%x00%cI", "--name-only", NOTES]);
    let mut at = HashMap::new();
    for entry in log.split('\0').skip(1) {
        let mut lines = entry.lines();
        let when = lines.next().unwrap_or("").to_owned();
        for path in lines.filter(|l| !l.is_empty()) {
            at.entry(path.replace('/', ""))
                .or_insert_with(|| when.clone());
        }
    }
    at
}

pub(super) fn verdict_rows(note: &str) -> Option<Vec<Item>> {
    let (first, rest) = note.split_once('\n').unwrap_or((note, ""));
    let found = verdict::parse(first.trim_end())?;
    let mut rows = vec![Item::new("verdict", -1, &found.verdict)];
    if let Some(c) = &found.counts {
        rows.push(Item::new("task", -1, &c.task));
        for (key, n) in [("round", c.round), ("must", c.must), ("should", c.should)] {
            rows.push(Item::new(key, -1, &n.to_string()));
        }
        if let Some(from) = &c.carried_from {
            rows.push(Item::new("carried-from", -1, from));
        }
    }
    rows.push(Item::new("notes", -1, rest.trim_end()));
    Some(rows)
}

pub fn reviews(root: &Path) -> Vec<Source> {
    let list = git(root, &["notes", "--ref", "review", "list"]);
    let pairs: Vec<(&str, &str)> = list.lines().filter_map(|l| l.split_once(' ')).collect();
    let ids: Vec<&str> = pairs.iter().map(|(blob, _)| *blob).collect();
    if ids.is_empty() {
        return Vec::new();
    }
    let texts = blobs(root, &ids);
    let at = written(root);
    pairs
        .iter()
        .zip(texts)
        .filter_map(|((_, commit), text)| {
            Some(Source::new(
                "verdict",
                commit,
                at.get(*commit).cloned(),
                verdict_rows(&text)?,
            ))
        })
        .collect()
}

pub fn lands(root: &Path, main: &str) -> Vec<Source> {
    let branch = format!("refs/heads/{main}");
    let log = git(
        root,
        &[
            "log",
            "--first-parent",
            "--format=%x00%H%x1f%cI%x1f%B",
            &branch,
        ],
    );
    log.split('\0')
        .skip(1)
        .filter_map(|entry| {
            let mut parts = entry.splitn(3, '\u{1f}');
            let (sha, at, body) = (parts.next()?, parts.next()?, parts.next()?);
            let rows = land_lines::parse(body);
            (!rows.is_empty()).then(|| Source::new("land", sha, Some(at.to_owned()), rows))
        })
        .collect()
}

pub fn messages_between(root: &Path, from: &str, to: &str) -> String {
    let range = format!("{from}..{to}");
    git(root, &["log", "--reverse", "--format=%B", &range])
}

pub fn last_round(root: &Path, task: &str, except: &str) -> u32 {
    let round = |s: &Source| {
        let get = |k: &str| s.rows.iter().find(|r| r.key == k).map(|r| r.value.as_str());
        let own = get("task") == Some(task) && get("carried-from").is_none();
        own.then(|| get("round")?.parse::<u32>().ok()).flatten()
    };
    reviews(root)
        .iter()
        .filter(|s| s.source != except)
        .filter_map(round)
        .max()
        .unwrap_or(0)
}
