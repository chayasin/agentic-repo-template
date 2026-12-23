use super::Lists;
use super::milestones::NOTE;
use super::tasks::Task;
use super::text::framed;
use std::collections::BTreeMap;

pub struct Entry {
    pub rel: String,
    pub id: String,
    pub state: String,
    pub title: String,
}

pub fn folders(all: &[Task]) -> String {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for t in all {
        if let Some((top, _)) = t.file.split_once('/') {
            *counts.entry(top).or_default() += 1;
        }
    }
    counts
        .iter()
        .map(|(l, n)| format!("- [{l}/]({l}/README.md) — {n} tasks"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn children(entries: &[Entry], dir: &str) -> (BTreeMap<String, usize>, Vec<String>) {
    let mut folders: BTreeMap<String, usize> = BTreeMap::new();
    let mut files = Vec::new();
    for e in entries {
        let rest = if dir.is_empty() {
            Some(e.rel.as_str())
        } else {
            e.rel.strip_prefix(dir).and_then(|r| r.strip_prefix('/'))
        };
        match rest.map(|r| r.split_once('/')) {
            Some(Some((first, _))) => *folders.entry(first.to_owned()).or_default() += 1,
            Some(None) => files.push(format!(
                "- [{}]({}) {} — {}",
                e.id,
                rest.unwrap_or(""),
                e.state,
                e.title
            )),
            None => {}
        }
    }
    (folders, files)
}

fn dirs_of(entries: &[Entry]) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for e in entries.iter().filter(|e| e.rel.contains('/')) {
        let mut at = String::new();
        let parts: Vec<&str> = e.rel.split('/').collect();
        for part in &parts[..parts.len() - 1] {
            at = if at.is_empty() {
                (*part).to_owned()
            } else {
                format!("{at}/{part}")
            };
            if !found.contains(&at) {
                found.push(at.clone());
            }
        }
    }
    found.sort();
    found
}

pub fn maps(place: &str, noun: &str, entries: &[Entry]) -> Lists {
    dirs_of(entries)
        .into_iter()
        .map(|dir| {
            let (folders, files) = children(entries, &dir);
            let mut lines: Vec<String> = folders
                .iter()
                .map(|(f, n)| format!("- [{f}/]({f}/README.md) — {n} {}", noun.to_lowercase()))
                .collect();
            lines.extend(files);
            let head = format!("# {noun} {dir}");
            (
                format!("{place}/{dir}/README.md"),
                framed(&head, NOTE, &lines.join("\n")),
            )
        })
        .collect()
}

pub fn tasks(ctx: &super::Ctx, all: &[Task]) -> Lists {
    let entries: Vec<Entry> = all
        .iter()
        .map(|t| Entry {
            rel: t.file.clone(),
            id: t.id.clone(),
            state: t.state.clone(),
            title: t.title.clone(),
        })
        .collect();
    maps(ctx.place(|p| &p.tasks), "Tasks", &entries)
}
