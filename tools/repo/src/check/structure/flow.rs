use super::shared::problem;
use crate::check::{Problem, Repo};
use crate::settings::SETTINGS_PATH;

pub fn check(repo: &Repo) -> Vec<Problem> {
    match repo.settings.active_profile() {
        Ok(_) => Vec::new(),
        Err(why) => vec![problem(SETTINGS_PATH, 0, "S-18", why)],
    }
}
