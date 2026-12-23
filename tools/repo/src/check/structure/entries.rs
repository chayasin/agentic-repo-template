use super::shared::{bare, parent, problem};
use crate::check::{Problem, Repo};
use std::collections::HashMap;

fn counts<'a>(repo: &'a Repo) -> HashMap<&'a str, usize> {
    let mut counts: HashMap<&str, usize> = HashMap::new();
    let files = repo.tree.files.iter().map(|e| e.path.as_str());
    for path in files.chain(repo.tree.folders.iter().map(String::as_str)) {
        let folder = parent(path);
        if !folder.is_empty() && path != folder {
            *counts.entry(folder).or_default() += 1;
        }
    }
    counts
}

fn cut(repo: &Repo, folder: &str) -> &'static str {
    let p = &repo.settings.places;
    let under =
        |place: &String| folder == bare(place) || folder.starts_with(&format!("{}/", bare(place)));
    if [&p.tasks, &p.questions, &p.requests, &p.sessions]
        .into_iter()
        .any(under)
    {
        "file by the day it opened, as docs/design/folders.md says: YYYY/MM, then DD"
    } else {
        "split it into subfolders by what a person looks for, with `repo split` or `repo move`"
    }
}

pub fn check(repo: &Repo) -> Vec<Problem> {
    let max = repo.settings.filing.max_entries;
    let mut over: Vec<(&str, usize)> = counts(repo)
        .into_iter()
        .filter(|(folder, n)| *n > max && !repo.settings.is_owner(&format!("{folder}/")))
        .collect();
    over.sort_unstable();
    over.into_iter()
        .map(|(folder, n)| {
            let message = format!(
                "{n} entries, over the limit of {max}; {}",
                cut(repo, folder)
            );
            problem(folder, 0, "S-16", message)
        })
        .collect()
}
