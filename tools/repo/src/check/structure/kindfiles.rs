use super::shared::{name_of, problem};
use crate::check::{Problem, Repo};
use crate::workkinds::{Kind, folder, parse};
use regex::Regex;
use std::sync::LazyLock;

const CHECK: &str = "S-20";

static RECIPE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^@?([a-z][a-z0-9_-]*)(?:\s[^:]*)?:(?:\s|$)").expect("re"));

pub fn recipes(justfile: &str) -> Vec<String> {
    justfile
        .lines()
        .filter_map(|l| RECIPE.captures(l))
        .map(|c| c[1].to_owned())
        .filter(|r| r != "export" && r != "set" && r != "alias")
        .collect()
}

struct Known {
    roles: String,
    recipes: Vec<String>,
    taken: Vec<String>,
}

fn known(repo: &Repo) -> Known {
    let justfile = std::fs::read_to_string(repo.root.join("justfile")).unwrap_or_default();
    let milestones = repo.settings.tasks.milestones.iter().map(|m| m.id.clone());
    Known {
        roles: repo
            .settings
            .places
            .roles_folder()
            .trim_end_matches('/')
            .to_owned(),
        recipes: recipes(&justfile),
        taken: repo
            .settings
            .ids
            .reserved
            .iter()
            .cloned()
            .chain(milestones)
            .collect(),
    }
}

fn faults(repo: &Repo, path: &str, kind: &Kind, known: &Known) -> Vec<String> {
    let mut found = Vec::new();
    if name_of(path).strip_suffix(".md") != Some(kind.name.as_str()) {
        found.push(format!("the name {} is not the file's name", kind.name));
    }
    if known.taken.contains(&kind.name) {
        found.push(format!(
            "{} is a reserved word or a milestone's name",
            kind.name
        ));
    }
    for step in &kind.steps {
        let role = format!("{}/{}.md", known.roles, step.role);
        if !repo.files.contains(role.as_str()) {
            found.push(format!(
                "the step's role {} has no role file {role}",
                step.role
            ));
        }
        let recipe = step.gate.strip_prefix("just ").unwrap_or("");
        if !known.recipes.iter().any(|r| r == recipe) {
            found.push(format!("the gate {} is not a justfile recipe", step.gate));
        }
    }
    found
}

pub fn check(repo: &Repo) -> Vec<Problem> {
    let place = format!("{}/", folder(repo.settings));
    let known = known(repo);
    let mut paths: Vec<&str> = repo
        .files
        .iter()
        .copied()
        .filter(|p| p.starts_with(place.as_str()) && p.ends_with(".md"))
        .filter(|p| name_of(p) != "README.md")
        .collect();
    paths.sort_unstable();
    let mut problems = Vec::new();
    for path in paths {
        let text = std::fs::read_to_string(repo.root.join(path)).unwrap_or_default();
        let messages = match parse(path, &text) {
            Ok(kind) => faults(repo, path, &kind, &known),
            Err(why) => vec![why],
        };
        problems.extend(
            messages
                .into_iter()
                .map(|m| problem(path, 1, CHECK, format!("kind file: {m}"))),
        );
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::recipes;

    #[test]
    fn the_recipes_are_read_from_the_justfile_and_its_variables_are_not() {
        let text = "set positional-arguments\nrepo := \"x\"\nexport A := \"1\"\n\n[positional-arguments]\ncheck part=\"all\" message=\"\": tools\n    @x\nland id result: tools\nlists:\n";
        assert_eq!(recipes(text), ["check", "land", "lists"]);
    }
}
