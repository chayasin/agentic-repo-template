use serde::Deserialize;
use std::path::Path;

mod adrs;
mod places;
mod years;

pub use adrs::Adrs;
pub use places::Places;
pub use years::Years;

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
#[serde(rename_all = "camelCase")]
pub struct Branches {
    pub main: String,
    #[serde(default)]
    pub work_types: Vec<String>,
    pub max_age_days: i64,
    pub stale_hours: i64,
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
    pub due: Option<String>,
}

#[derive(Deserialize)]
pub struct TaskSettings {
    #[serde(rename = "maxBuilders")]
    pub max_builders: usize,
    pub states: Vec<String>,
    pub milestones: Vec<Milestone>,
    #[serde(default = "starting_kinds")]
    pub kinds: Vec<String>,
    #[serde(default = "default_kind", rename = "defaultKind")]
    pub default_kind: String,
    #[serde(default, rename = "sectionsFrom")]
    pub sections_from: Option<String>,
}

const MIN_SLUG: usize = 10;

const STARTING_KINDS: [&str; 13] = [
    "feat", "fix", "refactor", "perf", "test", "docs", "chore", "ci", "research", "poc", "design",
    "ops", "goal",
];

fn starting_kinds() -> Vec<String> {
    STARTING_KINDS.map(String::from).to_vec()
}

fn default_kind() -> String {
    "feat".to_owned()
}

fn default_land_wait_minutes() -> u64 {
    60
}

fn default_max_slug() -> usize {
    60
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Filing {
    pub max_entries: usize,
    pub page_lines: usize,
    #[serde(default = "default_max_slug")]
    pub max_slug: usize,
}

#[derive(Deserialize, Default)]
pub struct IdSettings {
    #[serde(default)]
    pub reserved: Vec<String>,
    #[serde(default)]
    pub aliases: std::collections::BTreeMap<String, String>,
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
    pub flow: Option<crate::branch::flow::Flow>,
    #[serde(default)]
    pub requests: Requests,
    #[serde(default)]
    pub ids: IdSettings,
    #[serde(default)]
    pub adrs: Adrs,
    #[serde(default, rename = "checkProfiles")]
    pub check_profiles: crate::check::profiles::CheckProfiles,
    #[serde(flatten)]
    pub structure: crate::check::Structure,
    #[serde(flatten)]
    pub years: Years,
}

impl Settings {
    pub fn read(root: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(root.join(SETTINGS_PATH))
            .map_err(|e| format!("{SETTINGS_PATH}: {e}"))?;
        let settings = Self::parse(&text)?;
        crate::filing::learn(crate::ids::file_words(&settings, root));
        Ok(settings)
    }

    pub fn parse(text: &str) -> Result<Self, String> {
        let settings: Self =
            serde_yaml_ng::from_str(text).map_err(|e| format!("{SETTINGS_PATH}: {e}"))?;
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
