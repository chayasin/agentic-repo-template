mod scan;

use super::{Problem, Repo};
use toml::{Table, Value};

fn inside(path: &str, place: &str) -> bool {
    path.starts_with(&format!("{place}/"))
}

fn problem(path: &str, line: i64, target: &str, place: &str) -> Problem {
    Problem {
        path: path.into(),
        line,
        check: "S-25",
        message: format!("imports {target}; nothing outside {place}/ imports from it"),
    }
}

fn sources(repo: &Repo, place: &str) -> Vec<Problem> {
    let mut paths: Vec<&str> = repo
        .files
        .iter()
        .copied()
        .filter(|f| !inside(f, place) && scan::pattern(f).is_some())
        .collect();
    paths.sort_unstable();
    let mut problems = Vec::new();
    for path in paths {
        let Ok(text) = std::fs::read_to_string(repo.root.join(path)) else {
            continue;
        };
        for (line, target) in scan::specs(path, &text, place) {
            problems.push(problem(path, line, &target, place));
        }
    }
    problems
}

fn manifest(repo: &Repo, path: &str, place: &str) -> Vec<Problem> {
    let Ok(text) = std::fs::read_to_string(repo.root.join(path)) else {
        return Vec::new();
    };
    let Ok(table) = text.parse::<Table>() else {
        return Vec::new();
    };
    let mut problems = Vec::new();
    let patches = table.get("patch").and_then(Value::as_table);
    let patched = patches
        .into_iter()
        .flat_map(Table::values)
        .filter_map(Value::as_table);
    for deps in super::structure::dependency_tables(&table)
        .into_iter()
        .chain(patched)
    {
        for (key, value) in deps {
            let Some(to) = value.get("path").and_then(Value::as_str) else {
                continue;
            };
            let target = crate::build::resolve(path, to);
            if inside(&format!("{target}/"), place) {
                let at = text
                    .lines()
                    .position(|l| l.contains(key.as_str()))
                    .unwrap_or(0);
                let line = i64::try_from(at + 1).unwrap_or(1);
                problems.push(problem(path, line, &target, place));
            }
        }
    }
    problems
}

pub fn check(repo: &Repo) -> Vec<Problem> {
    let place = crate::pocs::folder(repo.settings);
    if !repo.folders.contains(place.as_str()) {
        return Vec::new();
    }
    let mut problems = sources(repo, &place);
    let mut manifests: Vec<&str> = repo
        .files
        .iter()
        .copied()
        .filter(|f| (*f == "Cargo.toml" || f.ends_with("/Cargo.toml")) && !inside(f, &place))
        .collect();
    manifests.sort_unstable();
    for path in manifests {
        problems.extend(manifest(repo, path, &place));
    }
    problems
}
