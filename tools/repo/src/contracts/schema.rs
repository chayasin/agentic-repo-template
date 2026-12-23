use super::cases;
use super::live::Live;
use super::load::{CASES, Cases, Doc, EXAMPLE, Files};
use jsonschema::{Registry, Validator};
use serde_json::Value;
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

pub(super) fn registry(files: &Files) -> Result<Registry<'static>, String> {
    files
        .schemas
        .iter()
        .try_fold(Registry::new(), |reg, doc| {
            reg.add(uri(doc), doc.value.clone())
        })
        .and_then(|reg| reg.prepare())
        .map_err(|e| format!("schemas: {e}"))
}

pub(super) fn build<'a>(registry: &'a Registry<'a>, doc: &Doc) -> Result<Validator, String> {
    jsonschema::options()
        .with_registry(registry)
        .with_base_uri(uri(doc))
        .build(&doc.value)
        .map_err(|e| format!("{}: not a valid schema: {e}", doc.name))
}

fn judge(files: &Files, validators: &[Option<Validator>], example: &Doc) -> Vec<String> {
    let Some(i) = files.schema_of(&example.rel, EXAMPLE) else {
        return vec![format!(
            "{}: no schema beside it of the same name",
            example.name
        )];
    };
    match &validators[i] {
        Some(validator) => errors(validator, &files.schemas[i].rel, example),
        None => Vec::new(),
    }
}

fn verdict(validator: &Validator, schema: &str, accepted: bool, doc: &Value) -> Option<String> {
    let found: Vec<String> = validator.iter_errors(doc).map(|e| e.to_string()).collect();
    match (accepted, found.is_empty()) {
        (false, true) => Some(format!("{schema} accepts it")),
        (true, false) => Some(format!("{schema} refuses it: {}", found.join("; "))),
        _ => None,
    }
}

fn judge_cases(files: &Files, validators: &[Option<Validator>], file: &Cases) -> Vec<String> {
    let Some(example) = files.example_of(file) else {
        return vec![format!(
            "{}: no example beside it to apply its rows to",
            file.name
        )];
    };
    let Some((validator, schema)) = files
        .schema_of(&file.rel, CASES)
        .and_then(|i| Some((validators[i].as_ref()?, &files.schemas[i].rel)))
    else {
        return Vec::new();
    };
    let found = match cases::parse(&file.text) {
        Ok(found) => found,
        Err(e) => return vec![format!("{}: {e}", file.name)],
    };
    found
        .iter()
        .filter_map(|case| {
            let problem = match cases::apply(&example.value, case) {
                Ok(doc) => verdict(validator, schema, case.accepted, &doc)?,
                Err(e) => e,
            };
            Some(format!(
                "{}: case {} (line {}): {problem}",
                file.name, case.name, case.line
            ))
        })
        .collect()
}

fn errors(validator: &Validator, schema: &str, doc: &Doc) -> Vec<String> {
    validator
        .iter_errors(&doc.value)
        .map(|e| {
            let at = e.instance_path().to_string();
            let at = if at.is_empty() {
                "(root)".to_owned()
            } else {
                at
            };
            format!("{}: {schema}: {e} at {at}", doc.name)
        })
        .collect()
}

fn judge_live(files: &Files, validators: &[Option<Validator>], live: &Live) -> Vec<String> {
    let Some(validator) = &validators[live.schema] else {
        return Vec::new();
    };
    errors(validator, &files.schemas[live.schema].rel, &live.doc)
}

pub fn check(files: &Files, live: &[Live]) -> Vec<String> {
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
    for example in &files.examples {
        problems.extend(judge(files, &validators, example));
    }
    for file in &files.cases {
        problems.extend(judge_cases(files, &validators, file));
    }
    for item in live {
        problems.extend(judge_live(files, &validators, item));
    }
    problems
}
