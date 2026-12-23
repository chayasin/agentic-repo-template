use super::TOOL;
use super::load::Files;
use super::schema::{build, registry, stem};
use jsonschema::Validator;
use serde_json::Value;
use std::path::Path;

pub struct Judge {
    validators: Vec<(String, Validator)>,
}

impl Judge {
    pub fn load(root: &Path, names: &[&str]) -> Self {
        let mut unread = Vec::new();
        let files = Files::read(root, TOOL, &mut unread);
        let Ok(registry) = registry(&files) else {
            return Self {
                validators: Vec::new(),
            };
        };
        let validators = files
            .schemas
            .iter()
            .filter(|doc| names.contains(&stem(doc)))
            .filter_map(|doc| Some((stem(doc).to_owned(), build(&registry, doc).ok()?)))
            .collect();
        Self { validators }
    }

    pub fn errors(&self, schema: &str, value: &Value) -> Option<Vec<String>> {
        let (_, validator) = self.validators.iter().find(|(n, _)| n == schema)?;
        let found = validator.iter_errors(value).map(|e| {
            let at = e.instance_path().to_string();
            if at.is_empty() {
                e.to_string()
            } else {
                format!("{at}: {e}")
            }
        });
        Some(found.collect())
    }
}
