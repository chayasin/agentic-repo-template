use super::shared::{bare, name_of, parent, problem};
use crate::check::{Problem, Repo};
use regex::Regex;
use std::collections::{HashMap, HashSet};

fn mapped_folders(text: &str) -> HashSet<String> {
    let found = Regex::new(r"`([^`/]+)/").expect("re");
    text.split('\n')
        .filter(|line| line.starts_with("| `"))
        .filter_map(|line| line.split('|').nth(1))
        .flat_map(|cell| found.captures_iter(cell).map(|c| c[1].to_string()))
        .collect()
}

pub fn placed(repo: &Repo) -> Vec<Problem> {
    let agents = repo.texts().get("AGENTS.md").unwrap_or("");
    let mapped = mapped_folders(agents);
    let top_folders = repo
        .tree
        .folders
        .iter()
        .filter(|f| !f.contains('/') && !mapped.contains(*f))
        .map(|f| {
            problem(
                f,
                0,
                "S-1",
                "a top folder that is not in the AGENTS.md map".into(),
            )
        });
    let listed = &repo.settings.structure.root_files.names;
    let root_files = repo
        .tree
        .files
        .iter()
        .filter(|e| !e.path.contains('/') && !listed.contains(&e.path))
        .map(|e| {
            let message = "a root file that is not on the settings' list".into();
            problem(&e.path, 0, "S-1", message)
        });
    top_folders.chain(root_files).collect()
}

fn inside_counts<'a>(repo: &'a Repo) -> HashMap<&'a str, usize> {
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for entry in &repo.tree.files {
        let mut folder = parent(&entry.path);
        while !folder.is_empty() {
            let readme = entry.path.len() == folder.len() + "/README.md".len()
                && entry.path.ends_with("/README.md");
            if !readme {
                *counts.entry(folder).or_default() += 1;
            }
            folder = parent(folder);
        }
    }
    counts
}

pub fn readme_only(repo: &Repo) -> Vec<Problem> {
    let p = &repo.settings.places;
    let places: Vec<&str> = [
        &p.requests,
        &p.questions,
        &p.tasks,
        &p.requirements,
        &p.sessions,
    ]
    .into_iter()
    .map(|s| bare(s))
    .collect();
    let counts = inside_counts(repo);
    repo.tree
        .folders
        .iter()
        .filter(|f| !repo.settings.is_owner(&format!("{f}/")))
        .filter(|f| !places.contains(&f.as_str()))
        .filter(|f| !counts.contains_key(f.as_str()))
        .map(|f| {
            problem(
                f,
                0,
                "S-2",
                "a folder that is empty or holds only a README".into(),
            )
        })
        .collect()
}

struct Patterns {
    request: Regex,
    adr: Regex,
    question: Regex,
    task: Regex,
    session: Regex,
    kebab: Regex,
    task_name: Regex,
}

fn patterns(repo: &Repo) -> Patterns {
    let n = &repo.settings.structure.names;
    let re = |p: &str| Regex::new(p).expect("name pattern");
    Patterns {
        request: re(&n.request.pattern),
        adr: re(&n.adr.pattern),
        question: re(&n.question.pattern),
        task: re(&n.task.pattern),
        session: re(&n.session.pattern),
        kebab: re(&n.kebab),
        task_name: re(r"^[a-z]-\d"),
    }
}

fn pattern_for<'a>(repo: &Repo, re: &'a Patterns, dir: &str, name: &str) -> &'a Regex {
    let p = &repo.settings.places;
    let is = |place: &String| dir == bare(place);
    let within = |place: &String| is(place) || dir.starts_with(&format!("{}/", bare(place)));
    if is(&p.requests) {
        &re.request
    } else if is(&p.adrs) {
        &re.adr
    } else if within(&p.questions) && name.starts_with("q-") {
        &re.question
    } else if within(&p.tasks) && re.task_name.is_match(name) {
        &re.task
    } else if dir.starts_with(&format!("{}/", bare(&p.sessions))) {
        &re.session
    } else {
        &re.kebab
    }
}

pub fn names(repo: &Repo) -> Vec<Problem> {
    let re = patterns(repo);
    let upper = &repo.settings.structure.names.allowed_upper;
    let files = repo.tree.files.iter().map(|e| e.path.as_str());
    let mut bad: Vec<&str> = files
        .chain(repo.tree.folders.iter().map(String::as_str))
        .filter(|p| !repo.settings.is_owner(p))
        .filter(|p| {
            let name = name_of(p);
            !(name.starts_with('.') || upper.iter().any(|u| u == name))
                && !pattern_for(repo, &re, parent(p), name).is_match(name)
        })
        .collect();
    bad.sort_unstable();
    bad.into_iter()
        .map(|p| {
            let message = "a name that breaks the naming rule of its folder".into();
            problem(p, 0, "S-3", message)
        })
        .collect()
}

fn misplaced(repo: &Repo, place: &str, tasks: bool, path: &str) -> Option<String> {
    let filing = &repo.settings.filing;
    let want = crate::filing::expected_dir(filing, bare(place), tasks, path)?;
    let here = parent(path);
    (here != want && !(filing.flat && here == bare(place))).then_some(want)
}

pub fn filed(repo: &Repo) -> Vec<Problem> {
    let p = &repo.settings.places;
    let mut found = Vec::new();
    for e in &repo.tree.files {
        for (place, tasks) in [(&p.tasks, true), (&p.questions, false)] {
            if let Some(want) = misplaced(repo, place, tasks, &e.path) {
                let message = format!("filed by its ID: it belongs in {want}/");
                found.push(problem(&e.path, 0, "S-3", message));
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_map_names_each_top_folder_of_a_row() {
        let text = "| Path |\n| `docs/` | x |\n| `.github/workflows/` | y |\nplain `no/` row\n";
        let found = mapped_folders(text);
        assert!(found.contains("docs") && found.contains(".github"));
        assert_eq!(found.len(), 2);
    }
}
