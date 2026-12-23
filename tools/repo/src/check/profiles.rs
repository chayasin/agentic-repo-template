use super::{Problem, Repo};
use crate::settings::{SETTINGS_PATH, Settings};
use serde::Deserialize;
use std::collections::BTreeMap;

const HARD: [&str; 10] = [
    "S-3", "S-6", "S-9", "S-10", "S-14", "S-15", "S-18", "S-24", "S-25", "S-26",
];

#[derive(Deserialize)]
pub struct CheckProfile {
    pub paths: Vec<String>,
    pub off: Vec<String>,
    #[serde(default)]
    pub reason: String,
}

#[derive(Deserialize, Default)]
pub struct CheckProfiles {
    #[serde(default)]
    pub profiles: BTreeMap<String, CheckProfile>,
}

fn named(off: &str) -> bool {
    off.strip_prefix("S-").is_some_and(|n| {
        !n.is_empty() && !n.starts_with('0') && n.bytes().all(|b| b.is_ascii_digit())
    })
}

fn may_turn_off(off: &str) -> bool {
    named(off) && !HARD.contains(&off)
}

fn under(path: &str, folder: &str) -> bool {
    let bare = folder.trim_end_matches('/');
    path == bare || path.starts_with(&format!("{bare}/"))
}

fn of_check(check: &str) -> &str {
    check.split_once(' ').map_or(check, |(id, _)| id)
}

pub fn is_off(settings: &Settings, path: &str, check: &str) -> bool {
    off_in(&settings.check_profiles, path, check)
}

pub fn off_in(profiles: &CheckProfiles, path: &str, check: &str) -> bool {
    let id = of_check(check);
    profiles.profiles.values().any(|p| {
        p.off.iter().any(|o| o == id && may_turn_off(o)) && p.paths.iter().any(|f| under(path, f))
    })
}

pub fn apply(repo: &Repo, problems: Vec<Problem>) -> Vec<Problem> {
    let main = super::gate::profiles_on_main(repo);
    let on_main = |p: &Problem| main.as_ref().is_none_or(|m| off_in(m, &p.path, p.check));
    problems
        .into_iter()
        .filter(|p| !(is_off(repo.settings, &p.path, p.check) && on_main(p)))
        .collect()
}

pub fn check(repo: &Repo) -> Vec<Problem> {
    let mut problems = Vec::new();
    for (name, profile) in &repo.settings.check_profiles.profiles {
        for off in &profile.off {
            let why = if !named(off) {
                format!("checkProfiles.{name} turns off {off}, which is not a check")
            } else if HARD.contains(&off.as_str()) {
                format!("checkProfiles.{name} turns off {off}, a hard rule no path may skip")
            } else {
                continue;
            };
            problems.push(Problem {
                path: SETTINGS_PATH.into(),
                line: 0,
                check: "S-18",
                message: why,
            });
        }
    }
    problems
}

pub fn lines(settings: &Settings) -> Vec<String> {
    settings
        .check_profiles
        .profiles
        .iter()
        .map(|(name, p)| {
            let off: Vec<&str> = p
                .off
                .iter()
                .map(String::as_str)
                .filter(|o| may_turn_off(o))
                .collect();
            format!(
                "checks {name}: {} off under {}; {}",
                off.join(", "),
                p.paths.join(", "),
                p.reason
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_soft_check_under_a_profile_path_is_off() {
        let text = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/conventions/settings.yaml"
        ))
        .expect("settings");
        let mut settings = Settings::parse(&text).expect("parse");
        settings.check_profiles.profiles.insert(
            "t".into(),
            CheckProfile {
                paths: vec!["lab/".into()],
                off: vec!["S-17".into(), "S-10".into(), "x".into()],
                reason: String::new(),
            },
        );
        assert!(is_off(&settings, "lab/a/b.rs", "S-17 warn"));
        assert!(!is_off(&settings, "labs/b.rs", "S-17"));
        assert!(!is_off(&settings, "lab/b.rs", "S-10"));
        assert!(!is_off(&settings, "lab/b.rs", "S-1"));
    }
}
