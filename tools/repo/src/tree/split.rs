use super::links::{Remap, Rewrite, rewrite_links};
use super::moving::{editable, relinked};
use crate::check::links::slug;
use crate::markdown::code_lines;
use crate::settings::Settings;
use regex::Regex;
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::sync::LazyLock;

struct Part {
    heading: String,
    file: String,
    lines: Vec<String>,
}

static SECOND: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^## (.+)$").expect("re"));
static ANY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^#{2,6} (.+)$").expect("re"));
static TITLE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^# (.+)$").expect("re"));
static NUMBER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\d+\.\s*").expect("re"));

fn name_parts(parts: &mut [Part]) {
    let mut used: Vec<String> = Vec::new();
    for part in parts {
        let base = slug(&NUMBER.replace(&part.heading, ""));
        let mut name = if base.is_empty() { "part".into() } else { base };
        while used.contains(&name) {
            name = format!("{name}-2");
        }
        part.file = format!("{name}.md");
        used.push(name);
    }
}

fn cut(text: &str) -> (Vec<String>, Vec<Part>) {
    let lines: Vec<&str> = text.split('\n').collect();
    let code = code_lines(&lines);
    let mut preamble = Vec::new();
    let mut parts: Vec<Part> = Vec::new();
    for (line, in_code) in lines.iter().zip(code) {
        let heading = SECOND.captures(line).filter(|_| !in_code);
        if let Some(h) = heading {
            parts.push(Part {
                heading: h[1].into(),
                file: String::new(),
                lines: vec![(*line).into()],
            });
        } else if let Some(last) = parts.last_mut() {
            last.lines.push((*line).into());
        } else {
            preamble.push((*line).into());
        }
    }
    name_parts(&mut parts);
    (preamble, parts)
}

fn anchors_of(parts: &[Part], folder: &str) -> HashMap<String, String> {
    let mut anchors = HashMap::new();
    for part in parts {
        for line in &part.lines {
            if let Some(h) = ANY.captures(line) {
                anchors.insert(slug(&h[1]), format!("{folder}/{}", part.file));
            }
        }
    }
    anchors
}

fn trimmed(lines: &[String]) -> String {
    format!("{}\n", lines.join("\n").trim_end())
}

fn pages(doc: &str, folder: &str, text: &str, remap: Remap) -> Vec<(String, String)> {
    let (preamble, parts) = cut(text);
    let relink = |body: &str, to: &str| {
        let job = Rewrite {
            from: doc,
            to,
            remap,
            rename_text: false,
        };
        rewrite_links(body, &job)
    };
    let title = TITLE
        .captures(&preamble.join("\n"))
        .map_or(folder.to_string(), |c| c[1].to_string());
    let mut map = vec![String::new(), "| Part | Holds |".into(), "|---|---|".into()];
    map.extend(
        parts
            .iter()
            .map(|p| format!("| [{0}]({0}) | {1} |", p.file, p.heading)),
    );
    let intro = relink(
        preamble.join("\n").trim_end(),
        &format!("{folder}/README.md"),
    );
    let readme = trimmed(&[vec![intro], map].concat());
    let mut files = vec![(format!("{folder}/README.md"), readme)];
    for part in &parts {
        let to = format!("{folder}/{}", part.file);
        let body = relink(&part.lines.join("\n"), &to);
        let head = [
            format!("# {}", part.heading),
            String::new(),
            format!("*Part of [{title}](README.md).*"),
            String::new(),
            body,
        ];
        files.push((to, trimmed(&head)));
    }
    files
}

pub fn split_doc(root: &Path, doc: &str) -> Result<Vec<String>, String> {
    let settings = Settings::read(root)?;
    let text = fs::read_to_string(root.join(doc)).map_err(|e| format!("{doc}: {e}"))?;
    let folder = doc.strip_suffix(".md").unwrap_or(doc);
    let anchors = anchors_of(&cut(&text).1, folder);
    let remap: Remap = &|path, anchor| {
        if path != doc {
            return (path.into(), anchor.into());
        }
        let home = anchors.get(anchor).filter(|_| !anchor.is_empty());
        let to = home
            .cloned()
            .unwrap_or_else(|| format!("{folder}/README.md"));
        (to, anchor.into())
    };
    let mut files = pages(doc, folder, &text, remap);
    for path in editable(root, &settings).into_iter().filter(|p| p != doc) {
        let before = fs::read_to_string(root.join(&path)).map_err(|e| format!("{path}: {e}"))?;
        let job = Rewrite {
            from: &path,
            to: &path,
            remap,
            rename_text: false,
        };
        let after = relinked(&settings, &path, &before, &job);
        if after != before {
            files.push((path, after));
        }
    }
    fs::create_dir_all(root.join(folder)).map_err(|e| e.to_string())?;
    for (path, body) in &files {
        fs::write(root.join(path), body).map_err(|e| format!("{path}: {e}"))?;
    }
    fs::remove_file(root.join(doc)).map_err(|e| e.to_string())?;
    Ok(files.into_iter().map(|(path, _)| path).collect())
}
