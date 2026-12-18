use serde::Deserialize;
use std::path::Path;

pub const SETTINGS_PATH: &str = "docs/conventions/settings.yaml";

#[derive(Deserialize)]
pub struct Names {
    pub names: Vec<String>,
}

#[derive(Deserialize)]
pub struct Paths {
    pub paths: Vec<String>,
}

#[derive(Deserialize)]
pub struct Folders {
    pub folders: Vec<String>,
    #[serde(default)]
    pub under: Vec<String>,
}

#[derive(Deserialize)]
pub struct Places {
    pub requests: String,
    pub adrs: String,
    pub questions: String,
    pub tasks: String,
    pub requirements: String,
    pub sessions: String,
    pub reference: String,
    pub status: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Branches {
    pub main: String,
    pub work_types: Vec<String>,
    pub max_age_days: i64,
    pub stale_hours: i64,
    pub max_diff_lines: usize,
    #[serde(default = "default_land_wait_minutes")]
    pub land_wait_minutes: u64,
    pub worktrees: String,
}

#[derive(Deserialize)]
pub struct Milestone {
    pub id: String,
    pub prefix: String,
    pub title: String,
    pub list: String,
    pub groups: Option<Vec<String>>,
}

#[derive(Deserialize)]
pub struct TaskSettings {
    #[serde(rename = "maxBuilders")]
    pub max_builders: usize,
    pub states: Vec<String>,
    pub milestones: Vec<Milestone>,
}

const MIN_SLUG: usize = 10;

fn default_land_wait_minutes() -> u64 {
    60
}

fn default_max_slug() -> usize {
    60
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Filing {
    pub thousands: u64,
    pub hundreds: u64,
    pub max_entries: usize,
    pub page_lines: usize,
    #[serde(default = "default_max_slug")]
    pub max_slug: usize,
    #[serde(default)]
    pub flat: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Requests {
    pub repeat_window: usize,
}

impl Default for Requests {
    fn default() -> Self {
        Requests { repeat_window: 5 }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub skipped_folders: Names,
    pub owner_paths: Paths,
    pub places: Places,
    pub map_hop: Folders,
    pub map_exempt: Folders,
    pub branches: Branches,
    pub tasks: TaskSettings,
    pub filing: Filing,
    #[serde(default)]
    pub requests: Requests,
    #[serde(flatten)]
    pub structure: crate::check::Structure,
}

impl Settings {
    pub fn read(root: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(root.join(SETTINGS_PATH))
            .map_err(|e| format!("{SETTINGS_PATH}: {e}"))?;
        let settings: Self =
            serde_yaml_ng::from_str(&text).map_err(|e| format!("{SETTINGS_PATH}: {e}"))?;
        if settings.filing.max_slug < MIN_SLUG {
            return Err(format!(
                "{SETTINGS_PATH}: filing.maxSlug is {}, under the least of {MIN_SLUG}",
                settings.filing.max_slug
            ));
        }
        Ok(settings)
    }

    pub fn is_owner(&self, path: &str) -> bool {
        self.owner_paths
            .paths
            .iter()
            .any(|p| path.starts_with(p.as_str()) || format!("{path}/") == *p)
    }
}
