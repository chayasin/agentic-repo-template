use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Context {
    pub budget_bytes: u64,
}

#[derive(Deserialize)]
pub struct Template {
    pub repo: String,
    pub version: String,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Adapt {
    #[serde(default)]
    pub stale_after_lands: Option<usize>,
    #[serde(default)]
    pub living: Vec<String>,
}

#[derive(Deserialize, Default)]
pub struct Years {
    #[serde(default)]
    pub context: Option<Context>,
    #[serde(default)]
    pub template: Option<Template>,
    #[serde(default)]
    pub adapt: Adapt,
}

impl Adapt {
    pub fn is_living(&self, areas_folder: &str, path: &str) -> bool {
        let areas = format!("{}/", areas_folder.trim_end_matches('/'));
        path.starts_with(&areas)
            || path.ends_with("/AGENTS.md")
            || self.living.iter().any(|p| path.starts_with(p.as_str()))
    }
}
