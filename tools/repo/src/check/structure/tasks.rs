use super::records::Rec;
use super::shared::{bare, name_of, problem};
use crate::check::{Problem, Repo, git, kept};
use crate::filing;
use crate::record::goals;
use regex::Regex;
use std::cell::LazyCell;
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

static DATE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\d{4}-\d{2}-\d{2}$").expect("re"));

struct Task<'a> {
    path: &'a str,
    letter: String,
    number: u64,
    id: String,
    milestone: String,
    state: String,
    title: String,
    heading: String,
    blocked_by: usize,
    next: f64,
    done: String,
    parent: String,
    opened: String,
    started: String,
}

fn read<'a>(path: &'a str, h: &Rec, letter: &str, number: u64) -> Task<'a> {
    Task {
        path,
        letter: letter.into(),
        number,
        id: h.text("id"),
        milestone: h.text("milestone"),
        state: h.text("state"),
        title: h.text("title"),
        heading: h.text("#"),
        blocked_by: h.count("blocked_by"),
        next: h.number("next"),
        done: h.text("done"),
        parent: h.text("parent"),
        opened: h.text("opened"),
        started: h.text("started"),
    }
}

fn is_open(t: &Task) -> bool {
    ["open", "claimed", "blocked"].contains(&t.state.as_str())
}

fn added(repo: &Repo) -> Option<HashSet<String>> {
    let base = kept::fork_point(&repo.settings.branches.main)?;
    let new = git::changes(&base).into_iter().filter(|(s, _)| s == "A");
    Some(new.map(|(_, p)| p).collect())
}

type Fresh<'a> =
    LazyCell<Option<HashSet<String>>, Box<dyn FnOnce() -> Option<HashSet<String>> + 'a>>;

fn is_new(fresh: &Fresh, path: &str) -> bool {
    fresh.as_ref().is_none_or(|set| set.contains(path))
}

fn name_problems(repo: &Repo, t: &Task, fresh: &Fresh) -> Vec<String> {
    let mut found = Vec::new();
    if t.id != filing::id_of(&t.letter, t.number) {
        found.push(format!("the id {} does not match the file name", t.id));
    }
    if t.heading != format!("{} — {}", t.id, t.title) {
        found.push("the # heading is not the id and the title".into());
    }
    let known = &repo.settings.tasks.milestones;
    match known.iter().find(|m| m.id == t.milestone) {
        None => found.push(format!(
            "the milestone {} is not in the settings",
            t.milestone
        )),
        Some(m)
            if t.letter.len() == 1
                && m.prefix.to_lowercase() != t.letter
                && is_new(fresh, t.path) =>
        {
            found.push(format!("{}'s task IDs start {}-", t.milestone, m.prefix));
        }
        Some(_) => {}
    }
    found
}

fn state_problems(repo: &Repo, t: &Task) -> Vec<String> {
    let states = &repo.settings.tasks.states;
    if !states.contains(&t.state) {
        return vec![format!(
            "the state {} is not {}",
            t.state,
            states.join(", ")
        )];
    }
    let closed = t.state == "done" || t.state == "dropped";
    if closed && !DATE.is_match(&t.done) {
        return vec![format!("a {} task needs its done date", t.state)];
    }
    if !closed && !t.done.is_empty() {
        return vec!["only a done or dropped task has a done date".into()];
    }
    if t.state == "blocked" && t.blocked_by == 0 {
        return vec!["a blocked task names what blocks it in blocked_by".into()];
    }
    Vec::new()
}

fn shared(all: &[Task], t: &Task, same: &HashMap<(String, u64), Vec<usize>>) -> Vec<String> {
    let mut found = Vec::new();
    let key = (t.letter.clone(), t.number);
    let files: Vec<&str> = same[&key]
        .iter()
        .map(|i| name_of(all[*i].path))
        .filter(|f| *f != name_of(t.path))
        .collect();
    if !files.is_empty() {
        found.push(format!("{} is also {}", t.id, files.join(", ")));
    }
    let ids: Vec<&str> = if t.next > 0.0 && is_open(t) {
        let same_next = all.iter().filter(|o| o.next == t.next);
        let others = same_next.filter(|o| is_open(o) && o.path != t.path);
        others.map(|o| o.id.as_str()).collect()
    } else {
        Vec::new()
    };
    if !ids.is_empty() {
        found.push(format!("next {} is also {}'s", t.next, ids.join(", ")));
    }
    found
}

fn parent_problems(all: &[Task], t: &Task) -> Vec<String> {
    let mut found = Vec::new();
    for (key, value) in [("opened", &t.opened), ("started", &t.started)] {
        if !value.is_empty() && !DATE.is_match(value) {
            found.push(format!("{key} is not a date (YYYY-MM-DD)"));
        }
    }
    if t.parent.is_empty() {
        return found;
    }
    let parent_of = |id: &str| {
        let one = all.iter().find(|o| o.id == id);
        one.map(|o| o.parent.as_str()).filter(|p| !p.is_empty())
    };
    if !all.iter().any(|o| o.id == t.parent) {
        found.push(format!("the parent {} is not a task", t.parent));
        return found;
    }
    let above = goals::climb(&t.id, parent_of);
    if above.cyclic {
        found.push(format!("{} sits in a cycle of parents", t.id));
    } else if above.chain.len() > goals::MOST_ABOVE {
        found.push(format!(
            "{} goals above it; goals nest at most {} deep",
            above.chain.len(),
            goals::MOST_ABOVE
        ));
    }
    found
}

pub fn headers(repo: &Repo) -> Vec<Problem> {
    let prefix = format!("{}/", bare(&repo.settings.places.tasks));
    let mut all = Vec::new();
    for (path, rec) in repo.records().iter() {
        let named = path.strip_prefix(&prefix).and_then(filing::task_parts);
        if let Some((letter, number)) = named {
            all.push(read(path, rec, &letter, number));
        }
    }
    let fresh: Fresh = LazyCell::new(Box::new(|| added(repo)));
    let mut same: HashMap<(String, u64), Vec<usize>> = HashMap::new();
    for (i, t) in all.iter().enumerate() {
        same.entry((t.letter.clone(), t.number))
            .or_default()
            .push(i);
    }
    let mut found = Vec::new();
    for t in &all {
        let messages = name_problems(repo, t, &fresh)
            .into_iter()
            .chain(shared(&all, t, &same))
            .chain(state_problems(repo, t))
            .chain(parent_problems(&all, t));
        found.extend(messages.map(|m| problem(t.path, 0, "S-5", m)));
    }
    found
}
