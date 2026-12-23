use super::filed::folder_date;
use super::header;
use super::shared::{bare, problem};
use crate::check::{Problem, Repo};
use crate::filing::adr;
use crate::ids::Ids;
use regex::Regex;
use std::sync::LazyLock;

static BULLET: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\*\*Status:\*\*\s*([a-z]+)").expect("re"));

struct Adr<'a> {
    path: &'a str,
    rel: &'a str,
    n: u64,
    id: String,
    date: String,
    status: String,
    bullet: String,
    note: String,
    amends: Vec<String>,
    superseded_by: String,
    topic: String,
}

fn read<'a>(path: &'a str, rel: &'a str, n: u64, text: &str) -> Adr<'a> {
    let h = header::read(text);
    let id = h.text("id");
    Adr {
        path,
        rel,
        n,
        id: if id.is_empty() {
            adr::id(adr::word(rel), n)
        } else {
            id
        },
        date: h.text("date"),
        status: h.text("status"),
        bullet: BULLET
            .captures(h.body)
            .map_or(String::new(), |c| c[1].into()),
        note: h.text("status_note"),
        amends: h.sequence("amends"),
        superseded_by: h.text("superseded_by"),
        topic: h.text("topic"),
    }
}

fn found(repo: &Repo, ids: &Ids, a: &Adr, known: &[&str]) -> Vec<String> {
    let mut found = Vec::new();
    let own = adr::id(adr::word(a.rel), a.n);
    if !ids.same(&a.id, &own) {
        found.push(format!("its id {} is not its file's, {own}", a.id));
    }
    let topics = &repo.settings.adrs.topics;
    if !topics.contains_key(&a.topic) {
        let listed: Vec<&str> = topics.keys().map(String::as_str).collect();
        found.push(format!(
            "its topic \"{}\" is not one of the settings' adrs.topics: {}",
            a.topic,
            listed.join(", ")
        ));
    }
    if a.status != a.bullet {
        found.push(format!(
            "the header says {}, the status line says {}",
            a.status, a.bullet
        ));
    }
    let named = a.amends.iter().chain(Some(&a.superseded_by));
    for id in named.filter(|id| !id.is_empty() && !known.iter().any(|k| ids.same(k, id))) {
        found.push(format!("names {id}, which is no ADR"));
    }
    let values = &repo.settings.structure.statuses.values;
    if values.iter().any(|s| a.note.starts_with(s.as_str())) {
        found.push("status_note repeats a status; keep only its free text".into());
    }
    if (a.status == "superseded") != !a.superseded_by.is_empty() {
        found.push("superseded and superseded_by go together".into());
    }
    found
}

fn repeated(all: &[Adr]) -> impl Iterator<Item = Problem> {
    all.iter().enumerate().filter_map(|(i, a)| {
        let twin = all[..i]
            .iter()
            .find(|b| b.n == a.n && adr::word(b.rel) == adr::word(a.rel))?;
        let message = format!("its number is also {}'s", twin.path);
        Some(problem(a.path, 0, "S-5", message))
    })
}

fn long(repo: &Repo, path: &str, text: &str) -> Option<Problem> {
    let aim = repo.settings.adrs.aim;
    let lines = text.trim_end().split('\n').count();
    let message = format!("{lines} lines, over the aim of {aim} for an ADR");
    (lines > aim).then(|| problem(path, 0, "S-4 warn", message))
}

fn successor(ids: &Ids, all: &[Adr], a: &Adr) -> Vec<Problem> {
    let next = all
        .iter()
        .find(|b| !a.superseded_by.is_empty() && ids.same(&b.id, &a.superseded_by));
    let Some(next) = next else {
        return Vec::new();
    };
    let mut found = Vec::new();
    if next.status != "accepted" {
        found.push(format!(
            "its successor {} is {}, not accepted",
            next.id, next.status
        ));
    }
    if !next.amends.iter().any(|x| ids.same(x, &a.id)) {
        found.push(format!(
            "its successor {} does not name it in amends",
            next.id
        ));
    }
    found
        .into_iter()
        .map(|m| problem(a.path, 0, "S-5", m))
        .collect()
}

fn misfiled(a: &Adr) -> Option<Problem> {
    let dir = folder_date(a.rel)?;
    let message = format!("filed by its date: its date is not in {dir}");
    (!a.date.starts_with(&dir)).then(|| problem(a.path, 0, "S-3", message))
}

pub fn headers(repo: &Repo) -> Vec<Problem> {
    let folder = bare(&repo.settings.places.adrs);
    let prefix = format!("{folder}/");
    let mut all: Vec<Adr> = Vec::new();
    let mut problems = Vec::new();
    for (path, text) in repo.texts().iter() {
        let Some(rel) = path.strip_prefix(&prefix) else {
            continue;
        };
        match adr::number(rel) {
            Some(n) => {
                all.push(read(path, rel, n, text));
                problems.extend(long(repo, path, text));
            }
            None => problems.extend(super::adrplace::misplaced(path, rel, text)),
        }
    }
    let ids = Ids::new(repo.settings, repo.root);
    let known: Vec<&str> = all.iter().map(|a| a.id.as_str()).collect();
    problems.extend(all.iter().flat_map(|a| {
        found(repo, &ids, a, &known)
            .into_iter()
            .map(|m| problem(a.path, 0, "S-5", m))
    }));
    problems.extend(repeated(&all));
    problems.extend(all.iter().filter_map(misfiled));
    problems.extend(all.iter().flat_map(|a| successor(&ids, &all, a)));
    problems
}
