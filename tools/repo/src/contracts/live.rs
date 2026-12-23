use super::load::{Doc, Files};
use super::schema::stem;
use crate::settings::SETTINGS_PATH;
use serde_json::Value;
use std::path::Path;

const LIVE: [(&str, &str); 1] = [("repo-settings", SETTINGS_PATH)];

pub struct Live {
    pub schema: usize,
    pub doc: Doc,
}

fn parse(root: &Path, path: &str) -> Option<Result<Value, String>> {
    let text = std::fs::read_to_string(root.join(path)).ok()?;
    Some(serde_yaml_ng::from_str::<Value>(&text).map_err(|e| e.to_string()))
}

pub fn read(root: &Path, files: &Files, problems: &mut Vec<String>) -> Vec<Live> {
    let mut found = Vec::new();
    for (name, path) in LIVE {
        let parsed = parse(root, path);
        let Some(schema) = files.schemas.iter().position(|s| stem(s) == name) else {
            if parsed.is_some() {
                problems.push(format!("{path}: its schema {name}.json is missing"));
            }
            continue;
        };
        match parsed {
            None => {}
            Some(Err(e)) => problems.push(format!("{path}: not readable YAML: {e}")),
            Some(Ok(value)) => found.push(Live {
                schema,
                doc: Doc {
                    name: path.to_owned(),
                    rel: path.to_owned(),
                    value,
                },
            }),
        }
    }
    found
}
