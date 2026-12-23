use super::super::{Repo, git};
use super::Hit;
use crate::settings::SETTINGS_PATH;
use serde::Deserialize;
use serde_yaml_ng::Value;

#[derive(Deserialize)]
pub struct Field {
    pub path: String,
    pub field: String,
    pub value: String,
}

#[derive(Deserialize, Default)]
pub struct Gated {
    #[serde(default)]
    pub paths: Vec<String>,
    #[serde(default)]
    pub fields: Vec<Field>,
}

pub fn under(path: &str, place: &str) -> bool {
    path.starts_with(place) || format!("{path}/") == place
}

pub fn on_main(repo: &Repo) -> Option<Value> {
    let main = &repo.settings.branches.main;
    git::out(&["rev-parse", "--verify", "--quiet", main])?;
    serde_yaml_ng::from_str(&git::show(main, SETTINGS_PATH)?).ok()
}

pub fn judged(repo: &Repo) -> Value {
    on_main(repo).unwrap_or_else(|| {
        let text = std::fs::read_to_string(repo.root.join(SETTINGS_PATH)).unwrap_or_default();
        serde_yaml_ng::from_str(&text).unwrap_or(Value::Null)
    })
}

impl Gated {
    pub fn of(settings: &Value) -> Self {
        settings
            .get("ownerGated")
            .and_then(|v| serde_yaml_ng::from_value(v.clone()).ok())
            .unwrap_or_default()
    }

    pub fn hits(&self, paths: &[String]) -> Vec<Hit> {
        paths
            .iter()
            .filter(|p| self.paths.iter().any(|g| under(p, g)))
            .map(|p| {
                (
                    p.clone(),
                    "an owner-gated path changed (ownerGated)".to_owned(),
                )
            })
            .collect()
    }
}
