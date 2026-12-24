use super::front::read;
use super::origins::{self, Recorded};
use crate::check::structure::shared::{bare, problem};
use crate::check::{Problem, Repo};
use crate::workkinds::{self, of_task};
use regex::Regex;
use std::collections::HashMap;
use std::sync::LazyLock;

const CHECK: &str = "S-5";

static TASK_ID: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^([A-Z]{1,2}|[a-z][a-z0-9]*(-[a-z][a-z0-9]*)*)-(0|[1-9][0-9]*)$").expect("re")
});

struct Task<'a> {
    path: &'a str,
    id: String,
    kind: String,
    typed: bool,
    parent: String,
    opened: String,
    started: String,
    moved: bool,
}

fn tasks<'a>(repo: &'a Repo) -> Vec<Task<'a>> {
    let prefix = format!("{}/", bare(&repo.settings.places.tasks));
    let records = repo
        .records()
        .iter()
        .filter(|(p, _)| p.starts_with(&prefix));
    let named = records.filter(|(p, _)| crate::filing::task_parts(&p[prefix.len()..]).is_some());
    named
        .map(|(path, r)| {
            let id = r.text("id");
            let named = r.text("kind");
            Task {
                path,
                kind: of_task(repo.settings, &named, &id),
                typed: !named.is_empty(),
                id,
                parent: r.text("parent"),
                opened: r.text("opened"),
                started: r.text("started"),
                moved: !r.text("alias").is_empty(),
            }
        })
        .collect()
}

fn parent_fault(all: &[Task], t: &Task) -> Option<String> {
    let parent = all
        .iter()
        .find(|o| !t.parent.is_empty() && o.id == t.parent)?;
    (parent.typed && parent.kind != "goal").then(|| {
        format!(
            "the parent {} is of kind {}; a parent is a goal",
            parent.id, parent.kind
        )
    })
}

fn from_faults(all: &[Task], t: &Task, text: &str, recorded: &Recorded) -> Vec<String> {
    let named = origins::named(text);
    named
        .iter()
        .filter_map(|id| match all.iter().find(|o| o.id == *id) {
            Some(o) if o.kind == "retro" => None,
            Some(o) => Some(format!(
                "from names {id}, of kind {}; only a retro task leads to another",
                o.kind
            )),
            None if TASK_ID.is_match(id) => Some(format!("from names {id}, which is no task")),
            None => recorded.fault(id, t.moved),
        })
        .collect()
}

fn follow_ups(body: &str) -> Vec<String> {
    let mut items: Vec<String> = Vec::new();
    let mut inside = false;
    for line in body.lines() {
        if let Some(heading) = line.strip_prefix("## ") {
            inside = heading.trim() == "Follow-ups";
            continue;
        }
        let more = line.starts_with(' ') && !line.trim().is_empty();
        if let Some(item) = line.strip_prefix("- ").filter(|_| inside) {
            items.push(item.to_owned());
        } else if let Some(last) = items.last_mut().filter(|_| inside && more) {
            last.push(' ');
            last.push_str(line.trim());
        }
    }
    items
}

fn ends_well(item: &str) -> bool {
    item.trim_end()
        .rsplit_once(" → ")
        .is_some_and(|(_, end)| end == "dropped" || TASK_ID.is_match(end))
}

fn body_faults(
    repo: &Repo,
    (t, body): (&Task, &str),
    kinds: &mut HashMap<String, Vec<String>>,
) -> Vec<String> {
    let mut found: Vec<String> = follow_ups(body)
        .into_iter()
        .filter(|i| !ends_well(i))
        .map(|i| format!("the follow-up \"{i}\" ends in neither → <task ID> nor → dropped"))
        .collect();
    let from = repo.settings.tasks.sections_from.as_deref().unwrap_or("");
    if from.is_empty() || t.opened.as_str() < from || t.started.is_empty() {
        return found;
    }
    let sections = kinds.entry(t.kind.clone()).or_insert_with(|| {
        let kind = workkinds::find(repo.root, repo.settings, &t.kind);
        kind.map(|k| k.sections).unwrap_or_default()
    });
    let held: Vec<&str> = body
        .lines()
        .filter_map(|l| l.strip_prefix("## "))
        .map(str::trim)
        .collect();
    for s in sections.iter().filter(|s| !held.contains(&s.as_str())) {
        found.push(format!(
            "its kind {} needs the section ## {s} once started",
            t.kind
        ));
    }
    found
}

pub fn check(repo: &Repo) -> Vec<Problem> {
    let all = tasks(repo);
    let recorded = Recorded::read(repo);
    let mut kinds = HashMap::new();
    let mut problems = Vec::new();
    for t in &all {
        let body = read(repo, t.path);
        let messages = parent_fault(&all, t)
            .into_iter()
            .chain(from_faults(&all, t, &body, &recorded))
            .chain(body_faults(repo, (t, &body), &mut kinds));
        problems.extend(messages.map(|m| problem(t.path, 0, CHECK, m)));
    }
    problems
}
