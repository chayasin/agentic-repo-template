use regex::Regex;
use serde_yaml_ng::Value;
use std::collections::HashMap;
use std::sync::LazyLock;

pub struct Field {
    pub key: String,
    pub idx: i64,
    pub value: String,
}

const RECORDS: [&str; 6] = [
    "request",
    "adr",
    "session",
    "question",
    "task",
    "requirement",
];

static HEADER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)\A---\n(.*?)\n---\n").expect("re"));
static TITLE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^# (.*)$").expect("re"));
static ADR_TITLE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^# ADR-\d{4} — (.+)$").expect("re"));
static NOW: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^## Now$").expect("re"));
static H2: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^## ").expect("re"));

fn number(n: &serde_yaml_ng::Number) -> String {
    match n.as_f64() {
        Some(f) if f.is_finite() && f.fract() == 0.0 && f.abs() < 1e15 => format!("{}", f as i64),
        Some(f) => f.to_string(),
        None => n.to_string(),
    }
}

fn plain_integers(block: &str) -> HashMap<&str, String> {
    block
        .lines()
        .filter_map(|l| {
            let (key, rest) = l.split_once(':')?;
            let digits = rest.trim().trim_start_matches('+');
            let ok = !digits.trim_start_matches('-').is_empty()
                && digits
                    .trim_start_matches('-')
                    .bytes()
                    .all(|b| b.is_ascii_digit());
            let value = digits.parse::<i64>().ok().filter(|_| ok)?;
            Some((key, value.to_string()))
        })
        .collect()
}

fn scalar(value: &Value) -> Option<String> {
    match value {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(number(n)),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

fn field(key: &str, idx: i64, value: String) -> Field {
    Field {
        key: key.into(),
        idx,
        value,
    }
}

fn header_fields(block: &str) -> Vec<Field> {
    let Ok(Value::Mapping(map)) = serde_yaml_ng::from_str::<Value>(block) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    let plain = plain_integers(block);
    for (key, value) in &map {
        let Some(key) = key.as_str() else { continue };
        if let (Value::String(_), Some(int)) = (value, plain.get(key)) {
            found.push(field(key, -1, int.clone()));
            continue;
        }
        if let Value::Sequence(items) = value {
            let strings = items.iter().filter_map(scalar);
            found.extend(strings.zip(0..).map(|(v, i)| field(key, i, v)));
        } else if let Some(text) = scalar(value) {
            found.push(field(key, -1, text));
        }
    }
    found
}

pub fn now_of(body: &str) -> String {
    let Some(at) = NOW.find(body) else {
        return String::new();
    };
    let rest = &body[at.end()..];
    H2.split(rest).next().unwrap_or("").trim().to_string()
}

fn sections_of(body: &str) -> Vec<Field> {
    H2.split(body)
        .skip(1)
        .map(|part| {
            let (heading, rest) = part.split_once('\n').unwrap_or((part, ""));
            field(&format!("## {}", heading.trim()), -1, rest.trim().into())
        })
        .collect()
}

fn messages_of(body: &str) -> Vec<Field> {
    vec![field("first", -1, crate::messages::first_line(body))]
}

fn body_fields(kind: &str, body: &str) -> Vec<Field> {
    let mut found = Vec::new();
    let title = if kind == "adr" { &ADR_TITLE } else { &TITLE };
    if let Some(c) = title.captures(body) {
        found.push(field("#", -1, c[1].to_string()));
    }
    match kind {
        "session" => found.push(field("now", -1, now_of(body))),
        "question" | "requirement" => found.extend(sections_of(body)),
        "request" => found.extend(messages_of(body)),
        _ => {}
    }
    found
}

pub fn record_fields(kind: &str, text: &str) -> Vec<Field> {
    if !RECORDS.contains(&kind) {
        return Vec::new();
    }
    let mut found = Vec::new();
    let mut body = text;
    if let Some(block) = HEADER.captures(text) {
        body = &text[block.get(0).map_or(0, |m| m.end())..];
        found = header_fields(&block[1]);
        found.retain(|f| {
            !matches!(f.key.as_str(), "#" | "now" | "lines") && !f.key.starts_with("## ")
        });
    }
    found.extend(body_fields(kind, body));
    if ["session", "question", "task"].contains(&kind) {
        let lines = text.trim_end().split('\n').count();
        found.push(field("lines", -1, lines.to_string()));
    }
    found
}

#[cfg(test)]
mod tests;
