use super::fact;
use crate::check::{Problem, Repo, git, kept};
use crate::ledger;

fn is_requirement(repo: &Repo, path: &str) -> bool {
    let place = repo.settings.places.requirements.trim_end_matches('/');
    let inside = path.strip_prefix(place).is_some_and(|r| r.starts_with('/'));
    inside && ledger::number_of(path).is_some()
}

fn edited(then: &str, now: &str) -> bool {
    !ledger::history_of(now).starts_with(ledger::history_of(then))
}

pub fn check(repo: &Repo) -> Vec<Problem> {
    let Some(base) = kept::compare_base(&repo.settings.branches.main) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for (status, path) in git::changes(&base) {
        if !is_requirement(repo, &path) {
            continue;
        }
        if status == "D" {
            found.push(fact(
                &path,
                "a requirement's file went; drop it instead".into(),
            ));
        } else if status == "M" {
            let then = git::show(&base, &path).unwrap_or_default();
            let now = std::fs::read_to_string(&path).unwrap_or_default();
            if edited(&then, &now) {
                found.push(fact(
                    &path,
                    "a history only grows; its old events changed or went".into(),
                ));
            }
        }
    }
    found
}
