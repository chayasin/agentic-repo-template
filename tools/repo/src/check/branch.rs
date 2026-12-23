use super::{Problem, Repo, git};
use crate::branch::names::{Branch, Known, parse};
use std::collections::HashSet;

pub fn leaves_records_to_main(name: &str, known: &Known) -> bool {
    !matches!(parse(name, known), Branch::Main | Branch::Other)
}

fn under_any(places: &[String], path: &str) -> bool {
    places
        .iter()
        .any(|r| path == r || path.starts_with(&format!("{r}/")))
}

pub fn records_left_to_main(repo: &Repo) -> impl Fn(&str) -> bool {
    let known = Known::new(repo.root, repo.settings);
    let skip = leaves_records_to_main(&checked_branch(), &known);
    let places = if skip { record_paths(repo) } else { Vec::new() };
    move |path| under_any(&places, path)
}

pub fn checked_branch() -> String {
    git::out(&["symbolic-ref", "--quiet", "--short", "HEAD"])
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| std::env::var("GITHUB_HEAD_REF").unwrap_or_default())
}

pub fn record_paths(repo: &Repo) -> Vec<String> {
    let p = &repo.settings.places;
    [
        &p.requests,
        &p.questions,
        &p.tasks,
        &p.requirements,
        &p.sessions,
        &p.status,
    ]
    .iter()
    .map(|x| x.trim_end_matches('/').to_owned())
    .collect()
}

fn task_ids(repo: &Repo) -> HashSet<String> {
    let folder = format!("{}/", repo.settings.places.tasks.trim_end_matches('/'));
    repo.files
        .iter()
        .filter_map(|path| crate::filing::task_parts(path.strip_prefix(&folder)?))
        .map(|(word, number)| crate::filing::id_of(&word, number))
        .collect()
}

fn changed_paths(base: &str) -> Vec<String> {
    let range = format!("{base}...HEAD");
    let Some(committed) = git::out(&["diff", "--name-only", &range]) else {
        return Vec::new();
    };
    let working = git::status_paths(&["--untracked-files=all"]);
    git::unique(
        committed
            .lines()
            .filter(|l| !l.is_empty())
            .map(str::to_owned)
            .chain(working),
    )
}

fn problem(path: &str, check: &'static str, message: String) -> Problem {
    Problem {
        path: path.to_owned(),
        line: 0,
        check,
        message,
    }
}

fn work_problems(repo: &Repo, name: &str, base: &str, id: Option<&str>) -> Vec<Problem> {
    let mut found = Vec::new();
    match id {
        Some(id) if !task_ids(repo).contains(id) => found.push(problem(
            name,
            "S-14 warn",
            format!("the branch names {id}, and no such task exists"),
        )),
        Some(_) => {}
        None => found.push(problem(
            name,
            "S-14 warn",
            "the branch name is not in the convention (docs/workflow/branches.md)".to_owned(),
        )),
    }
    let records = record_paths(repo);
    for path in changed_paths(base)
        .iter()
        .filter(|p| under_any(&records, p))
    {
        let message = "a work branch never writes records; the main checkout does (tadr-6)";
        found.push(problem(path, "S-14", message.to_owned()));
    }
    found
}

pub fn check(repo: &Repo) -> Vec<Problem> {
    let name = checked_branch();
    if name.is_empty() {
        return Vec::new();
    }
    let main = &repo.settings.branches.main;
    match parse(&name, &Known::new(repo.root, repo.settings)) {
        Branch::Other => work_problems(repo, &name, main, None),
        Branch::Work { id } => work_problems(repo, &name, main, Some(&id)),
        Branch::Hotfix { line, id } => {
            work_problems(repo, &name, &format!("release/{line}"), Some(&id))
        }
        Branch::Main | Branch::Release { .. } => Vec::new(),
    }
}
