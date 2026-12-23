use crate::settings::Settings;
use serde::Deserialize;
use std::path::Path;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Header {
    name: String,
    description: String,
    model: String,
    tools: Option<Vec<String>>,
    #[serde(default)]
    reads: Vec<String>,
    #[serde(default)]
    reads_when: serde_yaml_ng::Mapping,
}

pub struct Role {
    pub name: String,
    pub file: String,
    pub description: String,
    pub model: String,
    pub tools: Option<Vec<String>>,
    pub reads: Vec<String>,
    pub reads_when: Vec<(String, Vec<String>)>,
    pub brief: Vec<String>,
}

pub fn folder(settings: &Settings) -> String {
    settings
        .places
        .roles_folder()
        .trim_end_matches('/')
        .to_owned()
}

fn when(map: serde_yaml_ng::Mapping, file: &str) -> Result<Vec<(String, Vec<String>)>, String> {
    map.into_iter()
        .map(|(k, v)| {
            let key = k.as_str().map(str::to_owned);
            let paths: Option<Vec<String>> = serde_yaml_ng::from_value(v).ok();
            key.zip(paths)
                .ok_or_else(|| format!("{file}: readsWhen maps a condition to a list of paths"))
        })
        .collect()
}

pub fn parse(file: &str, text: &str) -> Result<Role, String> {
    let rest = text
        .strip_prefix("---\n")
        .ok_or_else(|| format!("{file}: no header"))?;
    let (head, body) = rest
        .split_once("\n---\n")
        .ok_or_else(|| format!("{file}: the header does not end"))?;
    let header: Header = serde_yaml_ng::from_str(head).map_err(|e| format!("{file}: {e}"))?;
    let brief = body
        .lines()
        .filter_map(|l| l.strip_prefix("- "))
        .map(str::to_owned)
        .collect();
    Ok(Role {
        reads_when: when(header.reads_when, file)?,
        name: header.name,
        file: file.to_owned(),
        description: header.description,
        model: header.model,
        tools: header.tools,
        reads: header.reads,
        brief,
    })
}

pub fn names(root: &Path, folder: &str) -> Vec<String> {
    let mut found: Vec<String> = std::fs::read_dir(root.join(folder))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter_map(|n| n.strip_suffix(".md").map(str::to_owned))
        .filter(|n| n != "README")
        .collect();
    found.sort();
    found
}

fn kebab(name: &str) -> bool {
    !name.is_empty()
        && name.split('-').all(|p| {
            !p.is_empty()
                && p.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
}

pub fn read(root: &Path, folder: &str, name: &str) -> Result<Role, String> {
    if !kebab(name) {
        return Err(format!("{name}: a role's name is lower-case kebab-case"));
    }
    let file = format!("{folder}/{name}.md");
    let Ok(text) = std::fs::read_to_string(root.join(&file)) else {
        let all = names(root, folder).join(", ");
        return Err(format!("{name}: no role file {file}; the roles are {all}"));
    };
    parse(&file, &text)
}

pub fn readable(root: &Path, folder: &str) -> Vec<Role> {
    names(root, folder)
        .iter()
        .filter_map(|n| read(root, folder, n).ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const BUILDER: &str = "---\nname: builder\ndescription: Builds.\nmodel: sonnet\ntools: [Read, Bash]\nreads: [a.md, b.md]\nreadsWhen: { \"z first\": [c.md], \"a later\": [d.md, e/] }\n---\n# builder\n\n- One rule.\n- Two rule.\n";

    #[test]
    fn a_role_file_gives_its_header_in_order_and_its_brief_lines() {
        let role = parse("docs/roles/builder.md", BUILDER).expect("role");
        assert_eq!(role.name, "builder");
        assert_eq!(role.tools, Some(vec!["Read".into(), "Bash".into()]));
        assert_eq!(role.reads, ["a.md", "b.md"]);
        let conditions: Vec<&str> = role.reads_when.iter().map(|(c, _)| c.as_str()).collect();
        assert_eq!(conditions, ["z first", "a later"]);
        assert_eq!(role.reads_when[1].1, ["d.md", "e/"]);
        assert_eq!(role.brief, ["One rule.", "Two rule."]);
    }

    #[test]
    fn a_role_name_that_is_not_plain_kebab_case_is_refused_before_any_read() {
        let dir = std::env::temp_dir();
        for name in ["../roles/builder", "Builder", "a--b", "-a", "a/b", ""] {
            let err = read(&dir, "docs/roles", name).err().unwrap_or_default();
            assert!(err.contains("kebab-case"), "{name}: {err}");
        }
        assert!(kebab("code-review-2"));
    }

    #[test]
    fn a_role_with_no_header_or_no_model_is_refused() {
        assert!(parse("x.md", "# x\n").is_err());
        let no_model = "---\nname: x\ndescription: D.\n---\n# x\n";
        assert!(parse("x.md", no_model).is_err());
        let bad_when = "---\nname: x\ndescription: D.\nmodel: opus\nreadsWhen: { a: 3 }\n---\n";
        assert!(parse("x.md", bad_when).is_err());
    }
}
