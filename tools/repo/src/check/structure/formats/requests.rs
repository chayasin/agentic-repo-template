use crate::check::structure::shared::{bare, name_of, problem};
use crate::check::{Problem, Repo};
use regex::Regex;
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader};
use std::sync::LazyLock;

const CHECK: &str = "S-9";

static HEADING: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^## (msg|R)-([0-9]{8})-([0-9]+)(?: · |$)").expect("re"));
static FILE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([0-9]{4})-([0-9]{2})-([0-9]{2})-").expect("re"));

pub struct Message<'a> {
    pub path: &'a str,
    pub line: i64,
    pub id: String,
    day: String,
    n: u64,
}

fn fence(line: &str) -> usize {
    line.bytes().take_while(|b| *b == b'`').count()
}

fn headings<'a>(repo: &Repo, path: &'a str) -> Vec<Message<'a>> {
    let Ok(file) = std::fs::File::open(repo.root.join(path)) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    let mut open = 0;
    for (n, line) in (1..).zip(BufReader::new(file).lines().map_while(Result::ok)) {
        let ticks = fence(&line);
        if open == 0 && ticks >= 3 {
            open = ticks;
        } else if open > 0 && ticks >= open && line.trim_end().len() == ticks {
            open = 0;
        } else if open == 0
            && let Some(c) = HEADING.captures(&line)
        {
            found.push(Message {
                path,
                line: n,
                id: format!("{}-{}-{}", &c[1], &c[2], &c[3]),
                day: c[2].to_owned(),
                n: c[3].parse().unwrap_or(0),
            });
        }
    }
    found
}

pub fn messages<'a>(repo: &'a Repo) -> Vec<Message<'a>> {
    let folder = format!("{}/", bare(&repo.settings.places.requests));
    let mut paths: Vec<&str> = repo
        .files
        .iter()
        .copied()
        .filter(|p| p.starts_with(folder.as_str()) && p.ends_with(".md"))
        .filter(|p| FILE.is_match(name_of(p)))
        .collect();
    paths.sort_unstable();
    paths.into_iter().flat_map(|p| headings(repo, p)).collect()
}

fn file_day(path: &str) -> String {
    FILE.captures(name_of(path))
        .map(|c| format!("{}{}{}", &c[1], &c[2], &c[3]))
        .unwrap_or_default()
}

fn placed(all: &[Message]) -> Vec<Problem> {
    let mut found = Vec::new();
    for (i, m) in all.iter().enumerate() {
        if m.day != file_day(m.path) {
            let why = format!("{}: its day is not its file's day", m.id);
            found.push(problem(m.path, m.line, CHECK, why));
        }
        let before = all[..i]
            .iter()
            .rev()
            .find(|o| o.path == m.path && o.day == m.day);
        if before.is_some_and(|o| o.n >= m.n) {
            let why = format!("{}: a day's counters go up within a file", m.id);
            found.push(problem(m.path, m.line, CHECK, why));
        }
    }
    found
}

fn counted(all: &[Message]) -> Vec<Problem> {
    let mut days: BTreeMap<&str, Vec<&Message>> = BTreeMap::new();
    for m in all {
        days.entry(m.day.as_str()).or_default().push(m);
    }
    let mut found = Vec::new();
    for (day, list) in days {
        let mut seen: BTreeMap<u64, &Message> = BTreeMap::new();
        for m in &list {
            if let Some(first) = seen.insert(m.n, m) {
                let why = format!("{}: used twice, also {}:{}", m.id, first.path, first.line);
                found.push(problem(m.path, m.line, CHECK, why));
            }
        }
        let last = list.last().map_or("", |m| m.path);
        let top = seen.keys().max().copied().unwrap_or(0);
        for k in (1..=top).filter(|k| !seen.contains_key(k)) {
            let why = format!("msg-{day}-{k} is missing: a day's counters have no gap");
            found.push(problem(last, 0, CHECK, why));
        }
    }
    found
}

pub fn check(repo: &Repo) -> Vec<Problem> {
    let all = messages(repo);
    let mut found = placed(&all);
    found.extend(counted(&all));
    found
}
