use super::super::Repo;
use super::super::profiles::CheckProfiles;
use super::rules;
use serde::Deserialize;
use serde_yaml_ng::Value;

#[derive(Deserialize)]
pub struct Excuse {
    pub check: String,
    pub path: String,
    pub until: String,
}

fn listed<T: for<'de> Deserialize<'de>>(settings: &Value, block: &str, key: &str) -> Vec<T> {
    settings
        .get(block)
        .and_then(|b| b.get(key))
        .and_then(|v| serde_yaml_ng::from_value(v.clone()).ok())
        .unwrap_or_default()
}

pub fn exceptions(repo: &Repo) -> Vec<Excuse> {
    let own = repo
        .settings
        .structure
        .exceptions
        .list
        .iter()
        .map(|e| Excuse {
            check: e.check.clone(),
            path: e.path.clone(),
            until: e.until.clone(),
        });
    let Some(main) = rules::on_main(repo) else {
        return own.collect();
    };
    let held: Vec<Excuse> = listed(&main, "exceptions", "list");
    own.filter_map(|e| {
        let there = held
            .iter()
            .find(|h| h.check == e.check && h.path == e.path)?;
        let until = e.until.clone().min(there.until.clone());
        Some(Excuse { until, ..e })
    })
    .collect()
}

pub fn warn_only(repo: &Repo) -> Vec<String> {
    let own = repo.settings.structure.warn_only.checks.clone();
    let Some(main) = rules::on_main(repo) else {
        return own;
    };
    let held: Vec<String> = listed(&main, "warnOnly", "checks");
    own.into_iter().filter(|c| held.contains(c)).collect()
}

pub fn profiles_on_main(repo: &Repo) -> Option<CheckProfiles> {
    let main = rules::on_main(repo)?;
    let held = main.get("checkProfiles").cloned();
    Some(
        held.and_then(|v| serde_yaml_ng::from_value(v).ok())
            .unwrap_or_default(),
    )
}
