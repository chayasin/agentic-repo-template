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

fn read(path: &str) -> String {
    std::fs::read_to_string(path).unwrap_or_default()
}

fn moved(base: &str, gone: &str, added: &[&str]) -> bool {
    let name = crate::filing::base(gone);
    let then = git::show(base, gone).unwrap_or_default();
    added
        .iter()
        .any(|a| crate::filing::base(a) == name && !edited(&then, &read(a)))
}

pub fn check(repo: &Repo, message: &str) -> Vec<Problem> {
    let Some(base) = kept::compare_base(&repo.settings.branches.main) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    let changes = git::changes(&base);
    let trailer = git::has_line(message, "Tree-Move: ");
    let added: Vec<&str> = changes
        .iter()
        .filter(|(s, p)| s == "A" && is_requirement(repo, p))
        .map(|(_, p)| p.as_str())
        .collect();
    for (status, path) in &changes {
        if !is_requirement(repo, path) {
            continue;
        }
        if status == "D" && trailer && moved(&base, path, &added) {
            continue;
        }
        if status == "D" {
            found.push(fact(
                path,
                "a requirement's file went; drop it instead".into(),
            ));
        } else if status == "M" {
            let then = git::show(&base, path).unwrap_or_default();
            if edited(&then, &read(path)) {
                found.push(fact(
                    path,
                    "a history only grows; its old events changed or went".into(),
                ));
            }
        }
    }
    found
}
