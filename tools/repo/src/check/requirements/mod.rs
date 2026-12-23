mod growth;
mod load;

use super::{Problem, Repo};
use crate::ledger::{self, Event};
use load::{Req, Task};

fn problem(path: &str, line: i64, check: &'static str, message: String) -> Problem {
    Problem {
        path: path.into(),
        line,
        check,
        message,
    }
}

fn fact(path: &str, message: String) -> Problem {
    problem(path, 0, "S-15", message)
}

fn coupling(path: &str, message: String) -> Problem {
    problem(path, 0, "S-15 warn", message)
}

fn filed(repo: &Repo, r: &Req) -> Option<Problem> {
    let place = repo.settings.places.requirements.trim_end_matches('/');
    let rest = r.path.strip_prefix(place)?.strip_prefix('/')?;
    let dir = crate::check::structure::folder_date(rest)?;
    let first = r.events.first().map_or("", |e| e.date.as_str());
    let message = format!("filed by the day it opened: its first event is not in {dir}");
    (!first.starts_with(&dir)).then(|| problem(&r.path, 0, "S-3", message))
}

fn header(repo: &Repo, r: &Req) -> Vec<Problem> {
    let mut found = Vec::new();
    let named = ledger::number_of(&r.path);
    let matches = |n: u64| r.id == format!("RQ-{n}") || r.id == format!("req-{n}");
    if !named.is_some_and(matches) {
        found.push(problem(
            &r.path,
            0,
            "S-5",
            format!("the id {} does not match the file name", r.id),
        ));
    }
    if let Some(why) = ledger::area_problem(&r.area) {
        found.push(problem(&r.path, 0, "S-5", why));
    }
    found.extend(filed(repo, r));
    if !ledger::STATES.contains(&r.state.as_str()) {
        let message = format!("the state {} is not {}", r.state, ledger::STATES.join(", "));
        found.push(problem(&r.path, 0, "S-5", message));
    }
    found
}

fn cites(repo: &Repo, e: &Event) -> bool {
    let stamp = crate::messages::day_of(&e.request).unwrap_or_default();
    let stamp = stamp.get(..6).unwrap_or("");
    let dir = format!(
        "{}/{}/{}/",
        repo.settings.places.requests.trim_end_matches('/'),
        stamp.get(..4).unwrap_or(""),
        stamp.get(4..).unwrap_or("")
    );
    let sql = "SELECT 1 FROM sections WHERE path LIKE ?1 AND heading LIKE ?2 LIMIT 1";
    let found = repo.db.query_row(
        sql,
        [format!("{dir}%"), format!("{} · %", e.request)],
        |_| Ok(()),
    );
    found.is_ok()
}

fn events(repo: &Repo, r: &Req) -> Vec<Problem> {
    let mut found = Vec::new();
    for e in &r.events {
        let line = ledger::line(e);
        if !cites(repo, e) {
            found.push(fact(
                &r.path,
                format!("{line}: {} is no owner's message", e.request),
            ));
        } else if ledger::request_date(&e.request).is_some_and(|d| e.date < d) {
            found.push(fact(
                &r.path,
                format!("{line}: the date is before its request's"),
            ));
        }
        if ledger::state_after(&e.kind).is_none() {
            found.push(fact(
                &r.path,
                format!("{line}: {} is not {}", e.kind, ledger::KINDS.join(", ")),
            ));
        }
    }
    let last = r.events.last().and_then(|e| ledger::state_after(&e.kind));
    if last != Some(r.state.as_str()) {
        let says = last.unwrap_or("nothing");
        found.push(fact(
            &r.path,
            format!("the header says {}, the history ends on {says}", r.state),
        ));
    }
    found
}

fn serving(r: &Req, t: &Task, undone: &[&String]) -> Vec<Problem> {
    let id = &r.id;
    let undoing = !t.undoes.is_empty();
    let mut found = Vec::new();
    if r.state == "dropped" && t.is_open() && !undoing {
        let message = format!("{} is open for {id}, which is dropped; drop it", t.id);
        found.push(coupling(&t.path, message));
    }
    if r.state == "wanted" && t.is_open() && undoing {
        let message = format!("{} undoes work, but {id} is wanted", t.id);
        found.push(coupling(&t.path, message));
    }
    if r.state == "dropped" && t.state == "done" && !undoing && !undone.contains(&&t.id) {
        let message = format!(
            "{id} is dropped and {} is done, but no task undoes it",
            t.id
        );
        found.push(coupling(&r.path, message));
    }
    found
}

fn tasks(reqs: &[Req], all: &[Task]) -> Vec<Problem> {
    let mut found = Vec::new();
    let live = all.iter().filter(|t| t.state != "dropped");
    let undone: Vec<&String> = live.flat_map(|t| &t.undoes).collect();
    for t in all {
        for id in &t.serves {
            match reqs.iter().find(|r| &r.id == id) {
                Some(r) => found.extend(serving(r, t, &undone)),
                None => {
                    let message = format!("for names {id}, which is no requirement");
                    found.push(coupling(&t.path, message));
                }
            }
        }
        for id in t
            .undoes
            .iter()
            .filter(|id| !all.iter().any(|o| &&o.id == id))
        {
            found.push(coupling(
                &t.path,
                format!("undoes names {id}, which is no task"),
            ));
        }
    }
    found
}

pub fn check(repo: &Repo, message: &str) -> rusqlite::Result<Vec<Problem>> {
    let reqs = load::requirements(repo.db)?;
    let all = load::tasks(repo.db)?;
    let mut problems: Vec<Problem> = reqs
        .iter()
        .flat_map(|r| header(repo, r).into_iter().chain(events(repo, r)))
        .collect();
    problems.extend(tasks(&reqs, &all));
    problems.extend(growth::check(repo, message));
    Ok(problems)
}
