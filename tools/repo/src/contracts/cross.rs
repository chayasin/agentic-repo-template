use super::load::EXAMPLE;
use super::load::{Doc, Files};
use super::schema::{stem, uri};
use serde_json::Value;
use std::collections::HashMap;

const DATA_KEYS: [&str; 4] = ["enum", "const", "examples", "default"];
const NAME_MAPS: [&str; 5] = [
    "properties",
    "patternProperties",
    "$defs",
    "definitions",
    "dependentSchemas",
];

fn refs<'a>(value: &'a Value, names: bool, out: &mut Vec<&'a str>) {
    match value {
        Value::Object(map) => {
            for (key, inner) in map {
                let keyword = !names;
                match (key.as_str(), inner) {
                    ("$ref", Value::String(target)) if keyword => out.push(target),
                    (k, _) if keyword && DATA_KEYS.contains(&k) => {}
                    (k, _) => refs(inner, keyword && NAME_MAPS.contains(&k), out),
                }
            }
        }
        Value::Array(items) => items.iter().for_each(|i| refs(i, false, out)),
        _ => {}
    }
}

fn normalise(joined: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for (i, part) in joined.split('/').enumerate() {
        match part {
            "." => {}
            ".." if i > 3 && parts.len() > 3 => {
                parts.pop();
            }
            _ => parts.push(part),
        }
    }
    parts.join("/")
}

fn resolve(base: &str, reference: &str) -> String {
    let target = reference.split('#').next().unwrap_or("");
    if target.is_empty() {
        return base.to_owned();
    }
    if target.contains("://") || !base.contains("://") {
        return target.to_owned();
    }
    let dir = base.rsplit_once('/').map_or(base, |(d, _)| d);
    normalise(&format!("{dir}/{target}"))
}

fn base_of(doc: &Doc) -> String {
    let own = uri(doc);
    match doc.value.get("$id").and_then(Value::as_str) {
        Some(id) => resolve(&own, id),
        None => own,
    }
}

fn index(files: &Files) -> HashMap<String, usize> {
    let mut known = HashMap::new();
    for (i, doc) in files.schemas.iter().enumerate() {
        known.insert(uri(doc), i);
        known.insert(base_of(doc), i);
    }
    known
}

fn reached(files: &Files) -> Vec<bool> {
    let known = index(files);
    let mut seen = vec![false; files.schemas.len()];
    let mut queue: Vec<usize> = files
        .examples
        .iter()
        .filter_map(|e| files.schema_of(&e.rel, EXAMPLE))
        .collect();
    while let Some(i) = queue.pop() {
        if std::mem::replace(&mut seen[i], true) {
            continue;
        }
        let mut found = Vec::new();
        refs(&files.schemas[i].value, false, &mut found);
        let base = base_of(&files.schemas[i]);
        queue.extend(found.iter().filter_map(|r| known.get(&resolve(&base, r))));
    }
    seen
}

fn duplicates(files: &Files) -> Vec<String> {
    let mut first: HashMap<&str, &str> = HashMap::new();
    let mut problems = Vec::new();
    for doc in &files.schemas {
        if let Some(other) = first.insert(stem(doc), &doc.name) {
            problems.push(format!("{}: same name as {other}", doc.name));
        }
    }
    problems
}

pub fn check(files: &Files, tool: bool) -> Vec<String> {
    let mut problems = duplicates(files);
    if tool && files.examples.is_empty() && files.cases.is_empty() {
        return problems;
    }
    let seen = reached(files);
    for (doc, seen) in files.schemas.iter().zip(seen) {
        if !seen {
            problems.push(format!(
                "{}: no example uses this schema and no schema with an example refers to it",
                doc.name
            ));
        }
    }
    problems
}
