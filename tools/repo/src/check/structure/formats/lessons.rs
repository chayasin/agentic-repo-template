use super::front::{files_in, read, split};
use super::requests::messages;
use crate::adapt::lesson;
use crate::check::structure::shared::{bare, problem};
use crate::check::{Problem, Repo, git};
use crate::contracts::Judge;
use crate::ids::{Family, Ids};
use regex::Regex;
use std::collections::HashMap;
use std::sync::LazyLock;

const CHECK: &str = "S-22";

static COMMIT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[0-9a-f]{7,64}$").expect("re"));

struct Lesson<'a> {
    path: &'a str,
    line: i64,
    id: String,
    why: Vec<String>,
}

fn parse<'a>(
    judge: &Judge,
    path: &'a str,
    (n, line): (i64, &str),
) -> Result<Lesson<'a>, Vec<String>> {
    if !line.starts_with("- ") {
        return Err(vec![
            "a lesson tag sits only on a brief line, a `- ` item".into(),
        ]);
    }
    let Some(found) = lesson::tag(line) else {
        return Err(vec![
            "the tag is not (lesson-<n>; why: <refs>; look again: YYYY-MM-DD)".into(),
        ]);
    };
    let refused = judge
        .errors(lesson::SCHEMA, &found.value())
        .unwrap_or_default();
    if !refused.is_empty() {
        return Err(refused
            .into_iter()
            .map(|e| format!("repo-lesson.json refuses it: {e}"))
            .collect());
    }
    Ok(Lesson {
        path,
        line: n,
        id: found.id,
        why: found.why,
    })
}

fn tagged<'a>(repo: &'a Repo, judge: &Judge) -> (Vec<Lesson<'a>>, Vec<Problem>) {
    let places = &repo.settings.places;
    let mut paths = files_in(repo, places.roles_folder());
    paths.extend(files_in(repo, places.kinds_folder()));
    let (mut lessons, mut problems) = (Vec::new(), Vec::new());
    for path in paths {
        let text = read(repo, path);
        let Some(front) = split(&text) else { continue };
        let lines = (front.first..).zip(front.body.lines());
        for (n, line) in lines.filter(|(_, l)| l.contains("(lesson-")) {
            match parse(judge, path, (n, line)) {
                Ok(lesson) => lessons.push(lesson),
                Err(why) => problems.extend(why.into_iter().map(|m| problem(path, n, CHECK, m))),
            }
        }
    }
    (lessons, problems)
}

struct Known {
    ids: Ids,
    tasks: Vec<String>,
    messages: Vec<String>,
    main: String,
}

fn known(repo: &Repo) -> Known {
    let prefix = format!("{}/", bare(&repo.settings.places.tasks));
    let records = repo
        .records()
        .iter()
        .filter(|(p, _)| p.starts_with(&prefix));
    let tasks = records.flat_map(|(_, r)| [r.text("id"), r.text("alias")]);
    Known {
        ids: Ids::new(repo.settings, repo.root),
        tasks: tasks.filter(|t| !t.is_empty()).collect(),
        messages: messages(repo).into_iter().map(|m| m.id).collect(),
        main: repo.settings.branches.main.clone(),
    }
}

fn real(known: &Known, r: &str) -> bool {
    let among = |list: &[String]| list.iter().any(|k| known.ids.same(k, r));
    match known.ids.parse(r).map(|id| id.family) {
        Some(Family::Task) => among(&known.tasks),
        Some(Family::Msg) => among(&known.messages),
        _ if COMMIT.is_match(r) => {
            git::out(&["merge-base", "--is-ancestor", r, &known.main]).is_some()
        }
        _ => false,
    }
}

pub fn check(repo: &Repo, judge: &Judge) -> Vec<Problem> {
    let (lessons, mut problems) = tagged(repo, judge);
    if lessons.is_empty() {
        return problems;
    }
    let known = known(repo);
    let mut first: HashMap<&str, &Lesson> = HashMap::new();
    for l in &lessons {
        if let Some(o) = first.get(l.id.as_str()) {
            let why = format!(
                "{} is also at {}:{}; an ID is on one line only",
                l.id, o.path, o.line
            );
            problems.push(problem(l.path, l.line, CHECK, why));
        } else {
            first.insert(&l.id, l);
        }
        for r in l.why.iter().filter(|r| !real(&known, r)) {
            let why = format!(
                "why names {r}: no task, message or commit on {}",
                known.main
            );
            problems.push(problem(l.path, l.line, CHECK, why));
        }
    }
    problems
}
