use super::load::{Doc, Files};
use jsonschema::{Registry, Validator};
use std::path::Path;

const BASE: &str = "https://contracts.invalid/";

pub fn uri(doc: &Doc) -> String {
    format!("{BASE}{}", doc.rel)
}

pub fn stem(doc: &Doc) -> &str {
    let file = Path::new(&doc.rel)
        .file_name()
        .and_then(|f| f.to_str())
        .unwrap_or(&doc.rel);
    file.strip_suffix(".json").unwrap_or(file)
}

pub struct Pairing {
    pub schema: usize,
    pub invalid: bool,
}

pub fn pair(files: &Files, fixture: &Doc) -> Option<Pairing> {
    let name = stem(fixture);
    let (schema, rest) = files
        .schemas
        .iter()
        .enumerate()
        .filter_map(|(i, s)| Some((i, name.strip_prefix(stem(s))?)))
        .filter(|(_, rest)| rest.is_empty() || rest.starts_with('.'))
        .max_by_key(|(i, _)| stem(&files.schemas[*i]).len())?;
    let invalid = rest == ".invalid" || rest.starts_with(".invalid.");
    Some(Pairing { schema, invalid })
}

fn registry(files: &Files) -> Result<Registry<'static>, String> {
    files
        .schemas
        .iter()
        .try_fold(Registry::new(), |reg, doc| {
            reg.add(uri(doc), doc.value.clone())
        })
        .and_then(|reg| reg.prepare())
        .map_err(|e| format!("schemas: {e}"))
}

fn build<'a>(registry: &'a Registry<'a>, doc: &Doc) -> Result<Validator, String> {
    jsonschema::options()
        .with_registry(registry)
        .with_base_uri(uri(doc))
        .build(&doc.value)
        .map_err(|e| format!("{}: not a valid schema: {e}", doc.name))
}

fn judge(files: &Files, validators: &[Option<Validator>], fixture: &Doc) -> Vec<String> {
    let Some(pairing) = pair(files, fixture) else {
        return vec![format!("{}: no schema to check it against", fixture.name)];
    };
    let Some(validator) = &validators[pairing.schema] else {
        return Vec::new();
    };
    let schema = &files.schemas[pairing.schema].rel;
    if pairing.invalid {
        return if validator.is_valid(&fixture.value) {
            vec![format!(
                "{}: marked invalid but {schema} accepts it",
                fixture.name
            )]
        } else {
            Vec::new()
        };
    }
    validator
        .iter_errors(&fixture.value)
        .map(|e| format!("{}: {schema}: {e} at {}", fixture.name, e.instance_path()))
        .collect()
}

pub fn check(files: &Files) -> Vec<String> {
    let registry = match registry(files) {
        Ok(r) => r,
        Err(e) => return vec![e],
    };
    let mut problems = Vec::new();
    let mut validators = Vec::new();
    for doc in &files.schemas {
        match build(&registry, doc) {
            Ok(v) => validators.push(Some(v)),
            Err(e) => {
                problems.push(e);
                validators.push(None);
            }
        }
    }
    for fixture in &files.fixtures {
        problems.extend(judge(files, &validators, fixture));
    }
    problems
}
