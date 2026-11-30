use super::header;
use super::shared::{bare, problem};
use crate::check::{Problem, Repo};
use regex::Regex;
use std::collections::HashSet;
use std::sync::LazyLock;

static BULLET: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\*\*Status:\*\*\s*([a-z]+)").expect("re"));
static FILE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\d{4})-.+\.md$").expect("re"));

struct Adr<'a> {
    path: &'a str,
    id: String,
    status: String,
    bullet: String,
    note: String,
    amends: Vec<String>,
    superseded_by: String,
}

fn read<'a>(path: &'a str, number: &str, text: &str) -> Adr<'a> {
    let h = header::read(text);
    let id = h.text("id");
    Adr {
        path,
        id: if id.is_empty() {
            format!("ADR-{number}")
        } else {
            id
        },
        status: h.text("status"),
        bullet: BULLET
            .captures(h.body)
            .map_or(String::new(), |c| c[1].into()),
        note: h.text("status_note"),
        amends: h.sequence("amends"),
        superseded_by: h.text("superseded_by"),
    }
}

fn found(repo: &Repo, a: &Adr, known: &HashSet<&str>) -> Vec<String> {
    let mut found = Vec::new();
    if a.status != a.bullet {
        found.push(format!(
            "the header says {}, the status line says {}",
            a.status, a.bullet
        ));
    }
    let named = a.amends.iter().chain(Some(&a.superseded_by));
    for id in named.filter(|id| !id.is_empty() && !known.contains(id.as_str())) {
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

pub fn headers(repo: &Repo) -> Vec<Problem> {
    let folder = bare(&repo.settings.places.adrs);
    let prefix = format!("{folder}/");
    let mut all: Vec<Adr> = Vec::new();
    if !repo.tree.files.iter().any(|e| e.path.starts_with(&prefix)) {
        return Vec::new();
    }
    for (path, text) in repo.texts().iter() {
        let direct = path.strip_prefix(&prefix).filter(|n| !n.contains('/'));
        if let Some(number) = direct.and_then(|n| FILE.captures(n)) {
            all.push(read(path, &number[1], text));
        }
    }
    let known: HashSet<&str> = all.iter().map(|a| a.id.as_str()).collect();
    all.iter()
        .flat_map(|a| {
            found(repo, a, &known)
                .into_iter()
                .map(|m| problem(a.path, 0, "S-5", m))
        })
        .collect()
}
