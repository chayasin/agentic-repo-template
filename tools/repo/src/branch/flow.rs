use super::{Ctx, git};
use crate::settings::{SETTINGS_PATH, Settings};
use serde::{Deserialize, Serialize};
use serde_yaml_ng::Value;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Deserialize, Serialize, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum RustAtLand {
    Scoped,
    Always,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Profile {
    pub review_high: String,
    pub review_low: String,
    pub review_rounds: u32,
    pub second_reviewer: bool,
    pub rust_at_land: RustAtLand,
    pub quick_path: bool,
    pub quick_path_max_lines: usize,
    pub full_check_before_review: bool,
}

#[derive(Deserialize)]
pub struct Flow {
    pub profile: String,
    pub profiles: BTreeMap<String, Profile>,
}

impl Settings {
    pub fn active_profile(&self) -> Result<(&str, &Profile), String> {
        let flow = self
            .flow
            .as_ref()
            .ok_or("docs/conventions/settings.yaml has no flow: the profile is set there")?;
        let found = flow.profiles.get(&flow.profile).ok_or_else(|| {
            let names: Vec<&str> = flow.profiles.keys().map(String::as_str).collect();
            format!(
                "flow.profile is {}, but flow.profiles names {}",
                flow.profile,
                names.join(", ")
            )
        })?;
        Ok((&flow.profile, found))
    }
}

pub fn profile_on(ctx: &Ctx, branch: &str) -> Result<Profile, String> {
    if ctx.settings.flow.is_some() {
        return ctx.settings.active_profile().map(|(_, p)| p.clone());
    }
    let there = git::run(
        &ctx.root,
        &["show", &format!("refs/heads/{branch}:{SETTINGS_PATH}")],
    )?;
    Settings::parse(&there)?
        .active_profile()
        .map(|(_, p)| p.clone())
}

fn shown(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        other => serde_yaml_ng::to_string(other)
            .unwrap_or_default()
            .trim()
            .to_owned(),
    }
}

pub fn show(settings: &Settings, knob: Option<&str>) -> Result<String, String> {
    let (name, profile) = settings.active_profile()?;
    let Value::Mapping(map) = serde_yaml_ng::to_value(profile).map_err(|e| e.to_string())? else {
        return Err("the profile is not a mapping".into());
    };
    if let Some(wanted) = knob {
        return map.get(wanted).map(shown).ok_or_else(|| {
            let names: Vec<String> = map.keys().map(shown).collect();
            format!("no knob {wanted}; the profile has {}", names.join(", "))
        });
    }
    let rows: Vec<String> = map
        .iter()
        .map(|(k, v)| format!("{}: {}", shown(k), shown(v)))
        .collect();
    let mut all = vec![format!("profile {name}")];
    all.extend(rows);
    all.extend(crate::check::profiles::lines(settings));
    Ok(all.join("\n"))
}
