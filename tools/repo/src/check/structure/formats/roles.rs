use super::areas;
use super::front::{exists, files_in, list, read, split, stem, text};
use crate::check::structure::shared::problem;
use crate::check::{Problem, Repo};
use serde_json::Value;

const CHECK: &str = "S-19";

fn header_faults(repo: &Repo, head: &Value, names: &[String]) -> Vec<String> {
    let mut found = Vec::new();
    let model = text(head, "model");
    if let Some(models) = &repo.settings.structure.models
        && model != "inherit"
        && !models.names.contains(&model)
    {
        found.push(format!(
            "the model {model} is neither inherit nor in models"
        ));
    }
    let when = head.get("readsWhen").and_then(Value::as_object);
    let conditional = when.into_iter().flatten().flat_map(|(_, v)| {
        let items = v.as_array().into_iter().flatten();
        items.filter_map(Value::as_str).map(str::to_owned)
    });
    for path in list(head, "reads").into_iter().chain(conditional) {
        if !exists(repo, &path) {
            found.push(format!("the read {path} does not exist"));
        }
    }
    for area in list(head, "areas") {
        if !names.contains(&area) {
            found.push(format!("the area {area} has no area file"));
        }
    }
    found
}

fn body_faults(name: &str, body: &str, first: i64) -> Vec<(i64, String)> {
    let mut found = Vec::new();
    let mut titled = false;
    for (n, line) in (first..).zip(body.lines()) {
        if line.trim().is_empty() {
            continue;
        }
        if !titled {
            titled = true;
            if line != format!("# {name}") {
                found.push((n, format!("the body opens with # {name}")));
            }
        } else if !line.starts_with("- ") {
            found.push((
                n,
                "the body holds brief lines only, each a `- ` item".into(),
            ));
        }
    }
    found
}

pub fn check(repo: &Repo) -> Vec<Problem> {
    let names = areas::names(repo);
    let mut problems = Vec::new();
    for path in files_in(repo, repo.settings.places.roles_folder()) {
        let text = read(repo, path);
        let Some(front) = split(&text) else {
            continue;
        };
        let mut found: Vec<(i64, String)> = Vec::new();
        if let Ok(head) = &front.head {
            found.extend(
                header_faults(repo, head, &names)
                    .into_iter()
                    .map(|m| (1, m)),
            );
        }
        found.extend(body_faults(stem(path), front.body, front.first));
        problems.extend(
            found
                .into_iter()
                .map(|(n, m)| problem(path, n, CHECK, format!("role file: {m}"))),
        );
    }
    problems
}
