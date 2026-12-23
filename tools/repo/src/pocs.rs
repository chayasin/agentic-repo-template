use crate::settings::Settings;
use serde_yaml_ng::{Mapping, Value};
use std::path::Path;

pub const SECTIONS: [&str; 7] = [
    "Question",
    "Measure",
    "Appetite",
    "Tried",
    "Result",
    "Verdict",
    "Rejected ideas",
];

pub struct Card {
    pub folder: String,
    pub path: String,
    pub header: Option<Mapping>,
    pub headings: Vec<(String, i64)>,
    pub question: String,
}

pub fn folder(settings: &Settings) -> String {
    settings
        .places
        .pocs_folder()
        .trim_end_matches('/')
        .to_owned()
}

pub fn is_card_folder(settings: &Settings, path: &str) -> bool {
    let place = folder(settings);
    path.strip_prefix(&format!("{place}/"))
        .is_some_and(|rest| !rest.is_empty() && !rest.contains('/'))
}

impl Card {
    pub fn text(&self, key: &str) -> String {
        match self.header.as_ref().and_then(|h| h.get(key)) {
            Some(Value::String(s)) => s.clone(),
            Some(Value::Number(n)) => n.to_string(),
            Some(Value::Bool(b)) => b.to_string(),
            _ => String::new(),
        }
    }

    pub fn list(&self, key: &str) -> Vec<String> {
        match self.header.as_ref().and_then(|h| h.get(key)) {
            Some(Value::Sequence(items)) => items
                .iter()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect(),
            Some(Value::String(s)) => vec![s.clone()],
            _ => Vec::new(),
        }
    }
}

fn header(text: &str) -> (Option<Mapping>, &str, i64) {
    let Some(rest) = text.strip_prefix("---\n") else {
        return (None, text, 0);
    };
    let Some((head, body)) = rest.split_once("\n---\n") else {
        return (None, text, 0);
    };
    let skipped = i64::try_from(head.lines().count()).unwrap_or(0) + 2;
    (serde_yaml_ng::from_str(head).ok(), body, skipped)
}

pub fn parse(folder: &str, path: &str, text: &str) -> Card {
    let (header, body, skipped) = header(text);
    let mut headings = Vec::new();
    let mut fenced = false;
    let mut question = String::new();
    let mut current = String::new();
    for (n, line) in body.lines().enumerate() {
        if line.starts_with("```") {
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        if let Some(name) = line.strip_prefix("## ") {
            current = name.trim().to_owned();
            let at = skipped + i64::try_from(n + 1).unwrap_or(0);
            headings.push((current.clone(), at));
        } else if current == SECTIONS[0] && question.is_empty() && !line.trim().is_empty() {
            question = line.trim().to_owned();
        }
    }
    Card {
        folder: folder.to_owned(),
        path: path.to_owned(),
        header,
        headings,
        question,
    }
}

pub fn read(root: &Path, settings: &Settings) -> Vec<Card> {
    let place = folder(settings);
    let mut names: Vec<String> = std::fs::read_dir(root.join(&place))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_dir())
        .filter_map(|e| e.file_name().into_string().ok())
        .collect();
    names.sort();
    names
        .into_iter()
        .filter_map(|name| {
            let folder = format!("{place}/{name}");
            let path = format!("{folder}/README.md");
            let text = std::fs::read_to_string(root.join(&path)).ok()?;
            Some(parse(&folder, &path, &text))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_card_gives_its_header_its_headings_and_its_question() {
        let text = "---\ntask: poc-5\nappetite: 2\npromotes: [feat-6]\n---\n# poc-5 — X\n\n## Question\n\nDoes it work?\n\n```\n## Not a heading\n```\n\n## Measure\n";
        let card = parse("poc/poc-5-x", "poc/poc-5-x/README.md", text);
        assert_eq!(card.text("task"), "poc-5");
        assert_eq!(card.text("appetite"), "2");
        assert_eq!(card.list("promotes"), vec!["feat-6"]);
        assert_eq!(card.question, "Does it work?");
        let names: Vec<&str> = card.headings.iter().map(|(h, _)| h.as_str()).collect();
        assert_eq!(names, vec!["Question", "Measure"]);
        assert_eq!(card.headings[0].1, 8);
        assert!(parse("f", "f/README.md", "# none\n").header.is_none());
    }
}
