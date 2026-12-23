use super::shared::{bare, problem};
use crate::check::{Problem, Repo};

pub fn folder_date(rest: &str) -> Option<String> {
    let dirs: Vec<&str> = rest.rsplit_once('/')?.0.split('/').collect();
    let number = |s: &str, n: usize| s.len() == n && s.bytes().all(|b| b.is_ascii_digit());
    (dirs.len() >= 2 && number(dirs[0], 4) && number(dirs[1], 2)).then(|| dirs.join("-"))
}

pub fn filed(repo: &Repo) -> Vec<Problem> {
    let p = &repo.settings.places;
    let mut found = Vec::new();
    for (path, rec) in repo.records().iter() {
        for (place, key) in [(&p.tasks, "opened"), (&p.questions, "asked")] {
            let rest = path.strip_prefix(&format!("{}/", bare(place)));
            let Some(dir) = rest.and_then(folder_date) else {
                continue;
            };
            if !rec.text(key).starts_with(&dir) {
                let message = format!("filed by the day it opened: its {key} is not in {dir}");
                found.push(problem(path, 0, "S-3", message));
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dated_folder_names_its_month_and_day() {
        assert_eq!(folder_date("2026/12/a.md").as_deref(), Some("2026-12"));
        assert_eq!(
            folder_date("2026/12/18/a.md").as_deref(),
            Some("2026-12-18")
        );
        assert_eq!(folder_date("d/0-999/0-99/a.md"), None);
        assert_eq!(folder_date("a.md"), None);
    }
}
