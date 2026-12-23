use serde::Deserialize;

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
    #[serde(default)]
    pub kinds: Option<String>,
    #[serde(default)]
    pub roles: Option<String>,
    #[serde(default)]
    pub areas: Option<String>,
    #[serde(default)]
    pub pocs: Option<String>,
    #[serde(default)]
    pub history: Option<String>,
}

impl Places {
    pub fn kinds_folder(&self) -> &str {
        self.kinds.as_deref().unwrap_or("docs/workflow/kinds/")
    }

    pub fn roles_folder(&self) -> &str {
        self.roles.as_deref().unwrap_or("docs/roles/")
    }

    pub fn areas_folder(&self) -> &str {
        self.areas.as_deref().unwrap_or("docs/areas/")
    }

    pub fn pocs_folder(&self) -> &str {
        self.pocs.as_deref().unwrap_or("poc/")
    }

    pub fn history_folder(&self) -> &str {
        self.history.as_deref().unwrap_or("docs/history/")
    }
}
