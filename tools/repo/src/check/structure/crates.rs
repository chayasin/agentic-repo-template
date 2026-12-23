use super::arrows::allowed;
use super::shared::problem;
use crate::check::{Problem, Repo};
use std::fs;
use toml::{Table, Value};

const KINDS: [&str; 3] = ["dependencies", "dev-dependencies", "build-dependencies"];

pub fn tables(manifest: &Table) -> Vec<&Table> {
    let mut found: Vec<&Table> = KINDS
        .iter()
        .filter_map(|k| manifest.get(*k).and_then(Value::as_table))
        .collect();
    if let Some(workspace) = manifest.get("workspace").and_then(Value::as_table) {
        found.extend(workspace.get("dependencies").and_then(Value::as_table));
    }
    let targets = manifest.get("target").and_then(Value::as_table);
    for target in targets.into_iter().flat_map(Table::values) {
        for kind in KINDS {
            found.extend(target.get(kind).and_then(Value::as_table));
        }
    }
    found
}

fn package<'a>(key: &'a str, value: &'a Value) -> &'a str {
    value.get("package").and_then(Value::as_str).unwrap_or(key)
}

fn resolved<'a>(key: &'a str, value: &'a Value, shared: &'a Table) -> &'a str {
    let inherited = value.get("workspace").and_then(Value::as_bool) == Some(true);
    match shared.get(key) {
        Some(entry) if inherited => package(key, entry),
        _ => package(key, value),
    }
}

fn line_of(text: &str, key: &str) -> i64 {
    let at = text.lines().position(|l| l.contains(key)).unwrap_or(0);
    i64::try_from(at + 1).unwrap_or(1)
}

fn folder_of(repo: &Repo, name: &str) -> Option<String> {
    let imports = &repo.settings.structure.imports;
    if imports.crate_prefix.is_empty() {
        let manifest = format!("{}/{name}/Cargo.toml", imports.crates);
        return repo
            .files
            .contains(manifest.as_str())
            .then(|| format!("{}/{name}", imports.crates));
    }
    let rest = name.strip_prefix(&format!("{}-", imports.crate_prefix))?;
    Some(format!("{}/{rest}", imports.crates))
}

fn used(repo: &Repo, text: &str, manifest: &Table, shared: &Table) -> Vec<(i64, String)> {
    let mut found = Vec::new();
    for table in tables(manifest) {
        for (key, value) in table {
            let name = resolved(key, value, shared);
            if let Some(folder) = folder_of(repo, name) {
                found.push((line_of(text, key), folder));
            }
        }
    }
    found
}

fn check_manifest(repo: &Repo, shared: &Table, path: &str, part: &str) -> Vec<Problem> {
    let Ok(text) = fs::read_to_string(repo.root.join(path)) else {
        return Vec::new();
    };
    let table = &repo.settings.structure.imports.allowed;
    let mut problems = Vec::new();
    if !table.contains_key(part) {
        let message = format!("{part} has no row in imports.allowed");
        problems.push(problem(path, 1, "S-12", message));
    }
    let manifest = match text.parse::<Table>() {
        Ok(manifest) => manifest,
        Err(error) => {
            let message = format!("{path} is not valid TOML: {}", error.message());
            problems.push(problem(path, 1, "S-12", message));
            return problems;
        }
    };
    for (line, to) in used(repo, &text, &manifest, shared) {
        if to != part && !allowed(repo, part).contains(&to) {
            let message = format!("{part} may not import {to}");
            problems.push(problem(path, line, "S-12", message));
        }
    }
    problems
}

fn shared(repo: &Repo, folder: &str) -> Table {
    let text = fs::read_to_string(repo.root.join(folder).join("Cargo.toml")).unwrap_or_default();
    let root = text.parse::<Table>().unwrap_or_default();
    root.get("workspace")
        .and_then(Value::as_table)
        .and_then(|w| w.get("dependencies"))
        .and_then(Value::as_table)
        .cloned()
        .unwrap_or_default()
}

pub fn check(repo: &Repo) -> Vec<Problem> {
    let folder = &repo.settings.structure.imports.crates;
    let shared = shared(repo, folder);
    let mut problems = Vec::new();
    for entry in &repo.tree.files {
        let Some(rest) = entry.path.strip_prefix(&format!("{folder}/")) else {
            continue;
        };
        let Some(dir) = rest.strip_suffix("/Cargo.toml") else {
            continue;
        };
        if !dir.contains('/') {
            problems.extend(check_manifest(
                repo,
                &shared,
                &entry.path,
                &format!("{folder}/{dir}"),
            ));
        }
    }
    problems
}
