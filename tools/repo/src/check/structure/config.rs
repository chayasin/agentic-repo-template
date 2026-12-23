use crate::settings::Names;
use serde::Deserialize;
use serde_yaml_ng::Mapping;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Lengths {
    pub aim: usize,
    pub limit: usize,
    pub now_aim: usize,
    #[serde(default)]
    pub always_loaded: Option<Vec<String>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileLines {
    pub limit: usize,
    pub test_limit: usize,
    pub extensions: Vec<String>,
}

#[derive(Deserialize)]
pub struct Pattern {
    pub pattern: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NameRules {
    pub request: Pattern,
    pub adr: Pattern,
    pub question: Pattern,
    pub task: Pattern,
    pub session: Pattern,
    pub kebab: String,
    pub allowed_upper: Vec<String>,
}

#[derive(Deserialize)]
pub struct Statuses {
    pub values: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatusExempt {
    pub no_status: Vec<String>,
    pub no_length: Vec<String>,
}

#[derive(Deserialize)]
pub struct Checks {
    pub checks: Vec<String>,
}

#[derive(Deserialize)]
pub struct Word {
    pub word: String,
    #[serde(rename = "use")]
    pub say: String,
    pub by: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Retired {
    pub words: Vec<Word>,
    pub exempt_paths: Vec<String>,
}

fn default_crates() -> String {
    "crates".into()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Imports {
    pub scope: String,
    pub packages: String,
    #[serde(default = "default_crates")]
    pub crates: String,
    #[serde(default)]
    pub crate_prefix: String,
    pub allowed: Mapping,
}

#[derive(Deserialize)]
pub struct Exception {
    pub check: String,
    pub path: String,
    pub until: String,
}

#[derive(Deserialize)]
pub struct Exceptions {
    pub list: Vec<Exception>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Structure {
    pub lengths: Lengths,
    pub root_files: Names,
    pub file_lines: FileLines,
    pub names: NameRules,
    pub statuses: Statuses,
    pub status_exempt: StatusExempt,
    pub warn_only: Checks,
    pub retired_words: Retired,
    pub imports: Imports,
    pub exceptions: Exceptions,
    #[serde(default)]
    pub models: Option<Names>,
}
