use super::plan::Move;
use regex::{Captures, Regex};
use std::collections::HashMap;

const ID_KEYS: [&str; 7] = [
    "parent",
    "blocked_by",
    "undoes",
    "from",
    "result",
    "amends",
    "superseded_by",
];

pub struct Fix {
    ids: HashMap<String, String>,
    paths: Vec<(String, String)>,
}

impl Fix {
    pub fn new(moves: &[Move]) -> Self {
        Fix {
            ids: moves
                .iter()
                .map(|m| (m.old.clone(), m.new.clone()))
                .collect(),
            paths: moves
                .iter()
                .map(|m| (m.from.clone(), m.to.clone()))
                .collect(),
        }
    }

    fn line(&self, key: &str, line: &str) -> String {
        let mut out = retoken(line, &self.ids);
        if key == "from" {
            out = messages(&out);
        }
        if key == "result" {
            for (from, to) in &self.paths {
                out = out.replace(from.as_str(), to);
            }
        }
        out
    }
}

fn retoken(line: &str, ids: &HashMap<String, String>) -> String {
    let word = Regex::new(r"\b[A-Za-z]+-\d+\b").expect("re");
    word.replace_all(line, |c: &Captures| {
        ids.get(&c[0]).cloned().unwrap_or_else(|| c[0].to_owned())
    })
    .into_owned()
}

fn messages(line: &str) -> String {
    let old = Regex::new(r"\bR-(\d{8}-\d+)\b").expect("re");
    old.replace_all(line, "msg-$1").into_owned()
}

fn header_lines(head: &str, fix: &Fix, moved: Option<&Move>) -> Vec<String> {
    let (mut out, mut key, mut has_kind) = (Vec::new(), String::new(), false);
    for line in head.lines() {
        if !line.starts_with([' ', '-']) {
            key = line.split(':').next().unwrap_or("").to_owned();
        }
        has_kind |= key == "kind";
        match (key.as_str(), moved) {
            ("id", Some(m)) => {
                out.push(format!("id: \"{}\"", m.new));
                if m.task {
                    out.push(format!("alias: \"{}\"", m.old));
                }
            }
            (k, _) if ID_KEYS.contains(&k) => out.push(fix.line(k, line)),
            _ => out.push(line.to_owned()),
        }
    }
    if let Some(m) = moved.filter(|m| m.task && !has_kind) {
        out.push(format!("kind: \"{}\"", m.kind));
    }
    out
}

pub fn bare_paths(text: &str, moves: &[Move]) -> String {
    let mut out = text.to_owned();
    for m in moves.iter().filter(|m| m.kind == "adr") {
        out = out.replace(&m.from, &m.to);
    }
    out
}

pub fn fix_text(text: &str, fix: &Fix, moved: Option<&Move>) -> String {
    let Some(end) = text.strip_prefix("---\n").and_then(|r| r.find("\n---\n")) else {
        return text.to_owned();
    };
    let head = &text[4..4 + end];
    let mut rest = text[4 + end + 5..].to_owned();
    if let Some(m) = moved {
        let heading = format!("# {} — ", m.old);
        if let Some(tail) = rest.strip_prefix(&heading) {
            rest = format!("# {} — {tail}", m.new);
        }
    }
    format!(
        "---\n{}\n---\n{rest}",
        header_lines(head, fix, moved).join("\n")
    )
}
