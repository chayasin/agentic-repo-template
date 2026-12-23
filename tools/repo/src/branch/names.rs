use regex::Regex;

const TASK: &str = "([a-z]+-[0-9]+)-[a-z0-9]+(?:-[a-z0-9]+)*";
const LINE: &str = "([0-9]+\\.[0-9]+)";

#[derive(Debug, PartialEq)]
pub enum Branch {
    Main,
    Work { id: String },
    Release { line: String },
    Hotfix { line: String, id: String },
    Other,
}

impl Branch {
    pub fn id(&self) -> Option<&str> {
        match self {
            Branch::Work { id } | Branch::Hotfix { id, .. } => Some(id),
            _ => None,
        }
    }

    pub fn kind(&self) -> &'static str {
        match self {
            Branch::Main => "main",
            Branch::Work { .. } => "work",
            Branch::Release { .. } => "release",
            Branch::Hotfix { .. } => "hotfix",
            Branch::Other => "other",
        }
    }
}

fn captures(pattern: &str, name: &str) -> Option<Vec<String>> {
    let found = Regex::new(pattern).expect("pattern").captures(name)?;
    Some(
        found
            .iter()
            .skip(1)
            .flatten()
            .map(|m| m.as_str().to_owned())
            .collect(),
    )
}

fn spelled(id: &str) -> String {
    match id.split_once('-') {
        Some((word, _)) if word.len() == 1 => id.to_uppercase(),
        _ => id.to_owned(),
    }
}

pub struct Known {
    pub main: String,
    pub types: Vec<String>,
}

impl Known {
    pub fn new(root: &std::path::Path, settings: &crate::settings::Settings) -> Self {
        Known {
            main: settings.branches.main.clone(),
            types: crate::workkinds::branch_types(root, settings),
        }
    }

    pub fn of(ctx: &super::Ctx) -> Self {
        Self::new(&ctx.root, &ctx.settings)
    }
}

pub fn parse(name: &str, known: &Known) -> Branch {
    if name == known.main {
        return Branch::Main;
    }
    if let Some(c) = captures(&format!("^release/{LINE}$"), name) {
        return Branch::Release { line: c[0].clone() };
    }
    if let Some(c) = captures(&format!("^hotfix/{LINE}/{TASK}$"), name) {
        return Branch::Hotfix {
            line: c[0].clone(),
            id: spelled(&c[1]),
        };
    }
    match captures(&format!("^([a-z]+)/{TASK}$"), name) {
        Some(c) if known.types.contains(&c[0]) => Branch::Work { id: spelled(&c[1]) },
        _ => Branch::Other,
    }
}

pub fn slug_of_task_file(file: &str) -> String {
    let file = file.rsplit('/').next().unwrap_or(file);
    let stem = file.strip_suffix(".md").unwrap_or(file);
    Regex::new("^[a-z]+-[0-9]+-")
        .expect("pattern")
        .replace(stem, "")
        .into_owned()
}

pub fn work_branch(kind: &str, id: &str, slug: &str) -> String {
    format!("{kind}/{}-{slug}", id.to_lowercase())
}

pub fn hotfix_branch(line: &str, id: &str, slug: &str) -> String {
    format!("hotfix/{line}/{}-{slug}", id.to_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings() -> Known {
        Known {
            main: "main".into(),
            types: ["feature", "fix", "docs", "chore"]
                .map(String::from)
                .to_vec(),
        }
    }

    #[test]
    fn a_task_word_id_is_read_from_a_branch_name_as_written() {
        let b = settings();
        assert_eq!(
            parse("feature/feat-102-export-button", &b),
            Branch::Work {
                id: "feat-102".into()
            }
        );
        assert_eq!(
            parse("hotfix/1.4/fix-103-crash", &b),
            Branch::Hotfix {
                line: "1.4".into(),
                id: "fix-103".into()
            }
        );
        assert_eq!(
            slug_of_task_file("2026/12/feat-102-export-button.md"),
            "export-button"
        );
        assert_eq!(
            work_branch("feature", "feat-102", "export"),
            "feature/feat-102-export"
        );
    }

    #[test]
    fn each_kind_of_branch_is_read_from_its_name_and_anything_else_is_outside() {
        let b = settings();
        assert_eq!(parse("main", &b), Branch::Main);
        assert_eq!(
            parse("feature/b-12-export-button", &b),
            Branch::Work { id: "B-12".into() }
        );
        assert_eq!(
            parse("release/1.4", &b),
            Branch::Release { line: "1.4".into() }
        );
        assert_eq!(
            parse("hotfix/1.4/b-13-crash", &b),
            Branch::Hotfix {
                line: "1.4".into(),
                id: "B-13".into()
            }
        );
        for name in [
            "develop",
            "wip",
            "feature/export",
            "spike/b-1-x",
            "release/1",
            "Feature/b-1-x",
        ] {
            assert_eq!(parse(name, &b), Branch::Other, "{name}");
        }
    }

    #[test]
    fn a_branch_is_named_from_its_type_its_task_id_and_the_task_files_slug() {
        let slug = slug_of_task_file("b-12-export-button.md");
        assert_eq!(work_branch("fix", "B-12", &slug), "fix/b-12-export-button");
        assert_eq!(
            hotfix_branch("1.4", "B-13", "crash"),
            "hotfix/1.4/b-13-crash"
        );
    }
}
