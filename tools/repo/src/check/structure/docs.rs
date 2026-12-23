use super::config::Structure;
use super::header;
use super::shared::{name_of, problem, starts_with_any};
use crate::check::{Problem, Repo};
use regex::Regex;
use std::sync::LazyLock;

static STATUS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"Status:[^A-Za-z0-9_]*([a-z]+)").expect("re"));

fn line_count(repo: &Repo, path: &str) -> Option<usize> {
    if let Some(rec) = repo.records().get(path) {
        return Some(rec.lines());
    }
    repo.texts()
        .get(path)
        .map(|text| text.trim_end().split('\n').count())
}

fn warns_over_aim(s: &Structure, path: &str) -> bool {
    match &s.lengths.always_loaded {
        Some(loaded) => starts_with_any(path, loaded),
        None => true,
    }
}

pub fn lengths(repo: &Repo) -> Vec<Problem> {
    let s = &repo.settings.structure;
    let (aim, limit) = (s.lengths.aim, s.lengths.limit);
    let mut problems = Vec::new();
    for entry in &repo.tree.files {
        let path = entry.path.as_str();
        if starts_with_any(path, &s.status_exempt.no_length) {
            continue;
        }
        let Some(lines) = line_count(repo, path) else {
            continue;
        };
        if lines > limit {
            let message = format!("{lines} lines, over the limit of {limit}");
            problems.push(problem(path, 0, "S-4", message));
        } else if lines > aim && warns_over_aim(s, path) {
            let message = format!("{lines} lines, over the aim of {aim}");
            problems.push(problem(path, 0, "S-4 warn", message));
        }
    }
    problems
}

fn adr_page(repo: &Repo, path: &str) -> bool {
    let folder = format!("{}/", repo.settings.places.adrs.trim_end_matches('/'));
    path.strip_prefix(&folder)
        .is_some_and(crate::filing::adr::is_split_page)
}

fn status_problem(repo: &Repo, path: &str, text: &str) -> Option<Problem> {
    let adrs = format!("{}/", repo.settings.places.adrs.trim_end_matches('/'));
    let level = if path.starts_with(&adrs) {
        "S-5"
    } else {
        "S-5 warn"
    };
    let body = header::read(text).body;
    let head = body.split('\n').take(8).collect::<Vec<_>>().join("\n");
    if !head.starts_with("# ") {
        return Some(problem(
            path,
            1,
            "S-5",
            "does not open with its title".into(),
        ));
    }
    if head.contains("Part of [") {
        return None;
    }
    let Some(found) = STATUS.captures(&head) else {
        return Some(problem(path, 0, level, "no status line".into()));
    };
    let allowed = &repo.settings.structure.statuses.values;
    let status = &found[1];
    let message = format!("status \"{status}\" is not one its kind allows");
    (!allowed.iter().any(|v| v == status)).then(|| problem(path, 0, level, message))
}

pub fn status_lines(repo: &Repo) -> Vec<Problem> {
    let no_status = &repo.settings.structure.status_exempt.no_status;
    repo.texts()
        .iter()
        .filter(|(p, _)| {
            p.contains('/') && !matches!(name_of(p), "README.md" | "AGENTS.md" | "CLAUDE.md")
        })
        .filter(|(p, _)| !starts_with_any(p, no_status))
        .filter(|(p, _)| !adr_page(repo, p))
        .filter_map(|(p, text)| status_problem(repo, p, text))
        .collect()
}
