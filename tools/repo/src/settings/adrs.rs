use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::Path;
use std::process::{Command, Stdio};

fn default_aim() -> usize {
    60
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Adrs {
    #[serde(default)]
    pub template_commit: Option<String>,
    #[serde(default = "default_aim")]
    pub aim: usize,
    #[serde(default)]
    pub topics: BTreeMap<String, String>,
}

impl Default for Adrs {
    fn default() -> Self {
        Adrs {
            template_commit: None,
            aim: default_aim(),
            topics: BTreeMap::new(),
        }
    }
}

impl Adrs {
    pub fn is_template(&self, root: &Path) -> bool {
        let Some(commit) = &self.template_commit else {
            return false;
        };
        Command::new("git")
            .args(["merge-base", "--is-ancestor", commit, "HEAD"])
            .current_dir(root)
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
    }
}
