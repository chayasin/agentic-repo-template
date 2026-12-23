use super::git::{self, Change};
use super::header;
use super::kinds::{Kind, Kinds};
use super::moves;
use super::{Problem, Repo};
use regex::Regex;
use std::collections::HashMap;

pub fn fork_point(main: &str) -> Option<String> {
    let found = git::out(&["merge-base", main, "HEAD"])
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty());
    found.or_else(|| git::out(&["rev-parse", "--verify", main]).map(|_| main.to_owned()))
}

pub fn compare_base(main: &str) -> Option<String> {
    let given = std::env::var("REPO_BASE").unwrap_or_default();
    let given = given.trim();
    let real = !given.is_empty() && !given.chars().all(|c| c == '0');
    if real && git::out(&["cat-file", "-e", &format!("{given}^{{commit}}")]).is_some() {
        return Some(given.to_owned());
    }
    fork_point(main)
}

fn parts(id: &str) -> Option<(String, u64)> {
    let (stamp, k) = crate::messages::split(id)?;
    Some((stamp.to_owned(), k))
}

fn ascending(old: &str, rest: &str) -> Option<usize> {
    let mut last = crate::messages::headings(old)
        .last()
        .and_then(|h| parts(&h.id));
    let added = crate::messages::headings(rest);
    for h in &added {
        let now = parts(&h.id)?;
        if last
            .as_ref()
            .is_some_and(|(s, k)| *s != now.0 || now.1 <= *k)
        {
            return None;
        }
        last = Some(now);
    }
    Some(added.len())
}

fn grows(then: &str, now: &str) -> bool {
    let (old, new) = (header::body(then), header::body(now));
    let Some(rest) = new.strip_prefix(old) else {
        return false;
    };
    if !(rest.is_empty() || rest.starts_with("\n## R-") || rest.starts_with("\n## msg-")) {
        return false;
    }
    let Some(added) = ascending(old, rest) else {
        return false;
    };
    match (
        crate::messages::counter(then),
        crate::messages::counter(now),
    ) {
        (Some(before), Some(after)) => after == before + added as u64,
        (None, _) => true,
        (Some(_), None) => false,
    }
}

fn quote_edits(kinds: &Kinds, sides: &[(&str, &[Change])]) -> Vec<Problem> {
    let edited = sides.iter().flat_map(|(commit, changes)| {
        changes
            .iter()
            .filter(|(s, p)| s == "M" && kinds.of(p) == Some(Kind::Request))
            .map(move |(_, p)| (*commit, p))
    });
    let changed = edited.filter(|(commit, p)| {
        let then = git::show(commit, p).unwrap_or_default();
        let now = std::fs::read_to_string(p).unwrap_or_default();
        !grows(&then, &now)
    });
    git::unique(changed.map(|(_, p)| p.clone()))
        .into_iter()
        .map(|path| Problem {
            path,
            line: 0,
            check: "S-9",
            message: Kind::Request.gone().to_owned(),
        })
        .collect()
}

fn rules(text: &str) -> Vec<(String, String)> {
    let body = text.split("## Rules").nth(1).unwrap_or("");
    let pattern = Regex::new(r"(?m)^([0-9]+)\. \*\*([^*]+)\*\*").expect("pattern");
    let mut found: Vec<(String, String)> = Vec::new();
    for m in pattern.captures_iter(body) {
        let (title, number) = (m[2].to_owned(), m[1].to_owned());
        match found.iter_mut().find(|(t, _)| *t == title) {
            Some(entry) => entry.1 = number,
            None => found.push((title, number)),
        }
    }
    found
}

fn rule_numbers(base: &str) -> Vec<Problem> {
    let before: HashMap<String, String> = rules(&git::show(base, "AGENTS.md").unwrap_or_default())
        .into_iter()
        .collect();
    let now = std::fs::read_to_string("AGENTS.md").unwrap_or_default();
    rules(&now)
        .into_iter()
        .filter_map(|(title, number)| {
            let was = before.get(&title).filter(|was| **was != number)?;
            Some(Problem {
                path: "AGENTS.md".to_owned(),
                line: 0,
                check: "S-9",
                message: format!(
                    "rule \"{title}\" moved from {was} to {number}; rules keep their number, or the commit says Renumber: AGENTS.md"
                ),
            })
        })
        .collect()
}

fn renumbers(message: &str, path: &str) -> bool {
    message
        .lines()
        .any(|line| line.strip_prefix("Renumber: ").map(str::trim) == Some(path))
}

pub fn check(repo: &Repo, message: &str) -> Vec<Problem> {
    let Some(base) = fork_point(&repo.settings.branches.main) else {
        return Vec::new();
    };
    let kinds = Kinds::new(&repo.settings.places);
    let from_base = git::changes(&base);
    let from_head = git::changes("HEAD");
    let all: Vec<Change> = from_base.iter().chain(&from_head).cloned().collect();
    let trailer = git::has_line(message, "Tree-Move: ");
    let sides: [(&str, &[Change]); 2] = [(&base, &from_base), ("HEAD", &from_head)];
    let wide = compare_base(&repo.settings.branches.main).unwrap_or_else(|| base.clone());
    let wide_changes = git::changes(&wide);
    let wider: [(&str, &[Change]); 2] = [(&wide, &wide_changes), ("HEAD", &from_head)];
    let mut problems = quote_edits(&kinds, if wide == base { &sides } else { &wider });
    problems.extend(moves::check(&kinds, &base, &all, trailer));
    if !renumbers(message, "AGENTS.md") {
        problems.extend(rule_numbers(&base));
    }
    problems
}
