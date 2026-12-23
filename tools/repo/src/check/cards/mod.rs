mod entries;

use super::{Problem, Repo};
use crate::pocs::{Card, SECTIONS};
use std::collections::{HashMap, HashSet};

fn problem(path: &str, line: i64, check: &'static str, message: String) -> Problem {
    Problem {
        path: path.into(),
        line,
        check,
        message,
    }
}

fn kinds(repo: &Repo) -> HashMap<String, String> {
    let tasks = format!("{}/", repo.settings.places.tasks.trim_end_matches('/'));
    let mut found = HashMap::new();
    for (path, rec) in repo.records().iter() {
        if !path.starts_with(&tasks) {
            continue;
        }
        let id = rec.text("id");
        let word = id.split('-').next().unwrap_or_default().to_owned();
        let kind = Some(rec.text("kind")).filter(|k| !k.is_empty());
        let kind = kind.unwrap_or(word);
        for name in [id, rec.text("alias")] {
            if !name.is_empty() {
                found.insert(name, kind.clone());
            }
        }
    }
    found
}

fn sections(card: &Card) -> Vec<Problem> {
    let found: Vec<&(String, i64)> = card
        .headings
        .iter()
        .filter(|(h, _)| SECTIONS.contains(&h.as_str()))
        .collect();
    let mut problems = Vec::new();
    let seen: HashSet<&str> = found.iter().map(|(h, _)| h.as_str()).collect();
    for missing in SECTIONS.iter().filter(|s| !seen.contains(*s)) {
        problems.push(problem(
            &card.path,
            0,
            "S-24",
            format!("no ## {missing} section"),
        ));
    }
    let order: Vec<&str> = SECTIONS
        .iter()
        .copied()
        .filter(|s| seen.contains(s))
        .collect();
    for ((heading, line), want) in found.iter().zip(order) {
        if heading != want {
            problems.push(problem(
                &card.path,
                *line,
                "S-24",
                format!(
                    "## {heading} is out of order; the sections run {}",
                    SECTIONS.join(", ")
                ),
            ));
            break;
        }
    }
    problems
}

fn kebab(slug: &str) -> bool {
    !slug.is_empty()
        && slug.split('-').all(|p| {
            !p.is_empty()
                && p.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
}

fn task(card: &Card, kinds: &HashMap<String, String>) -> Vec<String> {
    let task = card.text("task");
    let name = card.folder.rsplit('/').next().unwrap_or_default();
    let slug = name.strip_prefix(&format!("{task}-")).unwrap_or_default();
    let mut found = Vec::new();
    if task.is_empty() || !kebab(slug) {
        found.push(format!(
            "the folder {name} is not <task>-<slug> for task {task}"
        ));
    }
    match kinds.get(&task) {
        None if !task.is_empty() => found.push(format!("{task} is no task")),
        Some(kind) if kind != "poc" => {
            found.push(format!("{task} is a {kind} task, not a poc task"))
        }
        _ => {}
    }
    let promotes = card.list("promotes");
    let missing = promotes.iter().filter(|p| !kinds.contains_key(*p));
    found.extend(missing.map(|p| format!("promotes {p}, which is no task")));
    found
}

fn header(card: &Card, kinds: &HashMap<String, String>, today: &str) -> Vec<Problem> {
    let path = card.path.as_str();
    if card.header.is_none() {
        return vec![problem(path, 1, "S-24", "the card has no header".into())];
    }
    let mut problems: Vec<Problem> = task(card, kinds)
        .into_iter()
        .map(|why| problem(path, 1, "S-24", why))
        .collect();
    let expires = card.text("expires");
    if card.text("state") == "running" && !expires.is_empty() && expires.as_str() < today {
        let why = format!("still running past expires, {expires}: the verdict is due");
        problems.push(problem(path, 1, "S-24 warn", why));
    }
    problems
}

pub fn check(repo: &Repo) -> Vec<Problem> {
    let place = crate::pocs::folder(repo.settings);
    if !repo.folders.contains(place.as_str()) {
        return Vec::new();
    }
    let kinds = kinds(repo);
    let today = super::today();
    let mut problems = entries::top(repo, &place);
    for card in crate::pocs::read(repo.root, repo.settings) {
        problems.extend(header(&card, &kinds, &today));
        problems.extend(sections(&card));
        problems.extend(entries::entries(repo, &card));
    }
    problems
}
