use crate::settings::Settings;
use serde::Deserialize;
use std::path::Path;

const PLACEHOLDER: &str = "To write before the task starts.";

#[derive(Deserialize, Clone, Debug, PartialEq)]
pub struct Step {
    pub role: String,
    pub gate: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Header {
    name: String,
    branch_type: Option<String>,
    #[serde(default)]
    steps: Vec<Step>,
    #[serde(default)]
    sections: Vec<String>,
}

#[derive(Debug)]
pub struct Kind {
    pub name: String,
    pub branch_type: String,
    pub steps: Vec<Step>,
    pub sections: Vec<String>,
}

impl Kind {
    pub fn plain(name: &str) -> Self {
        Kind {
            name: name.to_owned(),
            branch_type: name.to_owned(),
            steps: Vec::new(),
            sections: Vec::new(),
        }
    }

    pub fn with_sections(&self, body: &str) -> String {
        let held: Vec<&str> = body
            .lines()
            .filter_map(|l| l.strip_prefix("## "))
            .map(str::trim)
            .collect();
        let missing: Vec<&String> = self
            .sections
            .iter()
            .filter(|s| !held.contains(&s.as_str()))
            .collect();
        if missing.is_empty() {
            return body.to_owned();
        }
        let added: String = missing
            .iter()
            .map(|s| format!("\n## {s}\n\n{PLACEHOLDER}\n"))
            .collect();
        format!("{}\n{added}", body.trim_end())
    }
}

pub fn folder(settings: &Settings) -> String {
    settings
        .places
        .kinds_folder()
        .trim_end_matches('/')
        .to_owned()
}

pub fn parse(file: &str, text: &str) -> Result<Kind, String> {
    let rest = text
        .strip_prefix("---\n")
        .ok_or_else(|| format!("{file}: no header"))?;
    let (head, _) = rest
        .split_once("\n---\n")
        .ok_or_else(|| format!("{file}: the header does not end"))?;
    let header: Header = serde_yaml_ng::from_str(head).map_err(|e| format!("{file}: {e}"))?;
    Ok(Kind {
        branch_type: header.branch_type.unwrap_or_else(|| header.name.clone()),
        name: header.name,
        steps: header.steps,
        sections: header.sections,
    })
}

pub fn find(root: &Path, settings: &Settings, name: &str) -> Result<Kind, String> {
    let file = format!("{}/{name}.md", folder(settings));
    match std::fs::read_to_string(root.join(&file)) {
        Ok(text) => parse(&file, &text),
        Err(_) => Ok(Kind::plain(name)),
    }
}

pub fn of_task(settings: &Settings, kind: &str, id: &str) -> String {
    if !kind.is_empty() {
        return kind.to_owned();
    }
    match id.split_once('-') {
        Some((word, _)) if word.len() > 1 && word.bytes().all(|b| b.is_ascii_lowercase()) => {
            word.to_owned()
        }
        _ => settings.tasks.default_kind.clone(),
    }
}

pub fn branch_types(root: &Path, settings: &Settings) -> Vec<String> {
    let kinds = crate::ids::kinds(settings, root);
    let mut types: Vec<String> = kinds
        .iter()
        .filter_map(|k| find(root, settings, k).ok())
        .map(|k| k.branch_type)
        .chain(settings.branches.work_types.iter().cloned())
        .collect();
    types.sort();
    types.dedup();
    types
}

#[cfg(test)]
mod tests;
