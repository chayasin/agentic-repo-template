use super::records::Rec;
use super::shared::{bare, name_of, problem};
use crate::check::{Problem, Repo};
use regex::Regex;
use std::cmp::Ordering;

struct Session<'a> {
    path: &'a str,
    date: String,
    order: f64,
    heading: String,
    title: String,
    now: String,
}

fn read<'a>(path: &'a str, h: &Rec) -> Session<'a> {
    Session {
        path,
        date: h.text("date"),
        order: h.number("order"),
        heading: h.text("#"),
        title: h.text("title"),
        now: h.text("now"),
    }
}

fn sessions<'a>(repo: &'a Repo) -> Vec<Session<'a>> {
    let folder = bare(&repo.settings.places.sessions);
    let pattern = format!(
        r"^{}/\d{{4}}/\d{{2}}/\d{{4}}-\d{{2}}-\d{{2}}-\d+-.+\.md$",
        regex::escape(folder)
    );
    let file = Regex::new(&pattern).expect("re");
    let found = repo.records().iter().filter(|(p, _)| file.is_match(p));
    found.map(|(p, r)| read(p, r)).collect()
}

fn newest<'a, 'b>(all: &'b [Session<'a>]) -> Option<&'b Session<'a>> {
    let by_newest = |a: &&Session, b: &&Session| -> Ordering {
        b.date.cmp(&a.date).then(b.order.total_cmp(&a.order))
    };
    all.iter().min_by(by_newest)
}

fn placement(s: &Session, file: &str) -> Vec<String> {
    let mut found = Vec::new();
    let number = file.get(11..).and_then(|r| r.split('-').next());
    if number != Some(s.order.to_string().as_str()) {
        found.push("the number in the file name is not its order".into());
    }
    let folder = format!(
        "/{}/{}/",
        s.date.get(..4).unwrap_or(""),
        s.date.get(5..7).unwrap_or("")
    );
    if !s.path.contains(&folder) {
        found.push("its folder is not the year and month of its date".into());
    }
    found
}

fn found(all: &[Session], s: &Session, latest: Option<&Session>) -> Vec<String> {
    let mut found = Vec::new();
    let file = name_of(s.path);
    if file.get(..10) != Some(s.date.as_str()) {
        found.push(format!("the date {} does not match the file name", s.date));
    }
    found.extend(placement(s, file));
    if s.heading != format!("{} — {}", s.date, s.title) {
        found.push("the # heading is not the date and the title".into());
    }
    if s.order.fract() != 0.0 || s.order < 1.0 || s.order.is_nan() {
        found.push("order is its place in the day, from 1".into());
    }
    let same: Vec<&str> = all
        .iter()
        .filter(|o| o.path != s.path && o.date == s.date && o.order == s.order)
        .map(|o| name_of(o.path))
        .collect();
    if !same.is_empty() {
        let message = format!(
            "order {} on {} is also {}",
            s.order,
            s.date,
            same.join(", ")
        );
        found.push(message);
    }
    if latest.is_some_and(|l| l.path == s.path) && s.now.is_empty() {
        found.push("the latest session needs ## Now; status.md takes it from there".into());
    }
    found
}

pub fn headers(repo: &Repo) -> Vec<Problem> {
    let all = sessions(repo);
    let latest = newest(&all);
    let mut out = Vec::new();
    for s in &all {
        out.extend(
            found(&all, s, latest)
                .into_iter()
                .map(|m| problem(s.path, 0, "S-5", m)),
        );
    }
    out
}

pub fn now_length(repo: &Repo) -> Vec<Problem> {
    let all = sessions(repo);
    let aim = repo.settings.structure.lengths.now_aim;
    let Some(s) = newest(&all) else {
        return Vec::new();
    };
    let lines = if s.now.is_empty() {
        0
    } else {
        s.now.split('\n').count()
    };
    let message =
        format!("its Now is {lines} lines, over the aim of {aim}; status.md is one screen");
    if lines > aim {
        vec![problem(s.path, 0, "S-4 warn", message)]
    } else {
        Vec::new()
    }
}
