use super::front::{exists, files_in, list, read, split, stem, text};
use crate::check::structure::shared::problem;
use crate::check::{Problem, Repo};
use std::collections::HashMap;

const CHECK: &str = "S-21";

struct Area<'a> {
    path: &'a str,
    name: String,
    retired: bool,
    paths: Vec<String>,
    exclude: Vec<String>,
    docs: Vec<String>,
    aliases: Vec<String>,
    parent: String,
}

fn areas<'a>(repo: &'a Repo) -> Vec<Area<'a>> {
    let mut found = Vec::new();
    for path in files_in(repo, repo.settings.places.areas_folder()) {
        let Some(Ok(head)) = split(&read(repo, path)).map(|f| f.head) else {
            continue;
        };
        found.push(Area {
            path,
            name: text(&head, "name"),
            retired: text(&head, "status") == "retired",
            paths: list(&head, "paths"),
            exclude: list(&head, "exclude"),
            docs: list(&head, "docs"),
            aliases: list(&head, "aliases"),
            parent: text(&head, "parent"),
        });
    }
    found
}

fn names_of(all: &[Area]) -> Vec<String> {
    let named = all.iter().map(|a| a.name.clone());
    named
        .chain(all.iter().flat_map(|a| a.aliases.clone()))
        .collect()
}

pub fn names(repo: &Repo) -> Vec<String> {
    names_of(&areas(repo))
}

fn covers(prefix: &str, path: &str) -> bool {
    path == prefix || (prefix.ends_with('/') && path.starts_with(prefix))
}

fn own_faults(repo: &Repo, a: &Area, names: &[String]) -> Vec<String> {
    let mut found = Vec::new();
    if a.name != stem(a.path) {
        found.push(format!("the name {} is not the file's name", a.name));
    }
    for e in &a.exclude {
        if !a.paths.iter().any(|p| covers(p, e)) {
            found.push(format!("the exclude {e} is under none of its paths"));
        }
    }
    for d in a.docs.iter().filter(|d| !exists(repo, d)) {
        found.push(format!("the doc {d} does not exist"));
    }
    if !a.parent.is_empty() && !names.contains(&a.parent) {
        found.push(format!("the parent {} is no area", a.parent));
    }
    found
}

fn cyclic(all: &[Area], start: &Area) -> bool {
    let mut at = start.parent.as_str();
    for _ in 0..=all.len() {
        if at == start.name {
            return true;
        }
        let Some(up) = all
            .iter()
            .find(|a| a.name == at || a.aliases.iter().any(|x| x == at))
        else {
            return false;
        };
        at = up.parent.as_str();
    }
    false
}

fn shared_faults(all: &[Area], a: &Area) -> Vec<String> {
    let mut found = Vec::new();
    let mut owners: HashMap<&str, Vec<&str>> = HashMap::new();
    for o in all {
        for n in std::iter::once(&o.name).chain(&o.aliases) {
            owners.entry(n.as_str()).or_default().push(o.path);
        }
    }
    for n in std::iter::once(&a.name).chain(&a.aliases) {
        if owners[n.as_str()].len() > 1 {
            found.push(format!("the name {n} is used twice across areas"));
        }
    }
    for p in a.paths.iter().filter(|_| !a.retired) {
        let live = all.iter().filter(|o| !o.retired && o.path != a.path);
        if let Some(o) = live.into_iter().find(|o| o.paths.contains(p)) {
            found.push(format!("the prefix {p} is also {}'s", o.name));
        }
    }
    if cyclic(all, a) {
        found.push(format!("{} sits in a cycle of parents", a.name));
    }
    found
}

pub fn check(repo: &Repo) -> Vec<Problem> {
    let all = areas(repo);
    let names = names_of(&all);
    let mut problems = Vec::new();
    for a in &all {
        let messages = own_faults(repo, a, &names)
            .into_iter()
            .chain(shared_faults(&all, a));
        problems.extend(messages.map(|m| problem(a.path, 1, CHECK, format!("area file: {m}"))));
    }
    problems
}
