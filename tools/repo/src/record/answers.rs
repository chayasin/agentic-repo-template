use super::inbox;
use super::text;
use serde_json::Value;
use serde_json::value::RawValue;
use std::io::Read;
use std::path::Path;

fn field<'a>(value: &'a Value, key: &str) -> Option<&'a Value> {
    value.get(key)
}

fn shown(value: &Value) -> Option<String> {
    match value {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        Value::Array(items) => {
            let parts: Vec<String> = items.iter().filter_map(shown).collect();
            (!parts.is_empty()).then(|| parts.join(", "))
        }
        Value::Object(_) => ["answer", "label", "text", "value"]
            .iter()
            .find_map(|k| field(value, k).and_then(shown)),
        _ => None,
    }
}

fn answer_pairs(value: &Value) -> Vec<(String, String)> {
    let Some(Value::Object(map)) = field(value, "answers") else {
        return Vec::new();
    };
    map.iter()
        .filter_map(|(k, v)| Some((k.clone(), shown(v)?)))
        .collect()
}

fn questions_of(input: &Value) -> Vec<&Value> {
    match field(input, "questions") {
        Some(Value::Array(questions)) => questions.iter().collect(),
        _ => Vec::new(),
    }
}

fn option_line(option: &Value) -> Option<String> {
    let label = field(option, "label")
        .and_then(shown)
        .or_else(|| shown(option))?;
    match field(option, "description").and_then(shown) {
        Some(d) if !d.is_empty() => Some(format!("- {label}: {d}")),
        _ => Some(format!("- {label}")),
    }
}

fn described(question: &Value) -> Vec<String> {
    let mut lines = Vec::new();
    let text = field(question, "question").and_then(shown);
    lines.push(format!("Question: {}", text.unwrap_or_default()));
    if let Some(header) = field(question, "header").and_then(shown) {
        lines.push(format!("Header: {header}"));
    }
    if matches!(field(question, "multiSelect"), Some(Value::Bool(true))) {
        lines.push("Multiple choices allowed: yes".into());
    }
    if let Some(Value::Array(options)) = field(question, "options") {
        lines.push("Options:".into());
        lines.extend(options.iter().filter_map(option_line));
    }
    lines
}

fn notes_for(roots: &[&Value], question: &str) -> Option<String> {
    roots.iter().find_map(|root| {
        let note = field(root, "annotations")?.get(question)?;
        let notes = field(note, "notes").and_then(shown);
        let preview = field(note, "preview").and_then(shown);
        let parts: Vec<String> = [
            notes.map(|n| format!("Notes: {n}")),
            preview.map(|p| format!("Preview: {p}")),
        ]
        .into_iter()
        .flatten()
        .collect();
        (!parts.is_empty()).then(|| parts.join("\n"))
    })
}

fn unshaped(response: &Value, raw: Option<&str>) -> Option<String> {
    match response {
        Value::Null => None,
        Value::String(s) if s.trim().is_empty() => None,
        Value::String(s) => Some(format!("Answers: {s}")),
        _ => raw.map(|r| format!("Response: {r}")),
    }
}

pub fn render(root: &Value, raw_response: Option<&str>) -> Option<String> {
    let input = field(root, "tool_input").unwrap_or(&Value::Null);
    let response = field(root, "tool_response").unwrap_or(&Value::Null);
    let mut pairs = answer_pairs(response);
    if pairs.is_empty() {
        pairs = answer_pairs(input);
    }
    let loose = if pairs.is_empty() {
        Some(unshaped(response, raw_response)?)
    } else {
        None
    };
    let roots = [response, input];
    let mut blocks: Vec<String> = Vec::new();
    let mut used: Vec<&str> = Vec::new();
    for question in questions_of(input) {
        let mut lines = described(question);
        let name = field(question, "question")
            .and_then(shown)
            .unwrap_or_default();
        if let Some((k, answer)) = pairs.iter().find(|(k, _)| *k == name) {
            lines.push(format!("Answer: {answer}"));
            used.push(k);
        }
        lines.extend(notes_for(&roots, &name));
        blocks.push(lines.join("\n"));
    }
    for (q, a) in pairs.iter().filter(|(k, _)| !used.contains(&k.as_str())) {
        blocks.push(format!("Question: {q}\nAnswer: {a}"));
    }
    blocks.extend(loose);
    Some(blocks.join("\n\n"))
}

#[derive(serde::Deserialize)]
struct Parts<'a> {
    #[serde(borrow)]
    tool_response: Option<&'a RawValue>,
}

pub fn from_hook(raw: &str) -> Option<(Value, Option<String>)> {
    let root = serde_json::from_str::<Value>(raw).ok()?;
    let response = serde_json::from_str::<Parts>(raw)
        .ok()
        .and_then(|p| p.tool_response)
        .map(RawValue::get);
    let words = render(&root, response);
    Some((root, words))
}

pub fn capture(cwd: &Path, raw: &str) {
    let dir = inbox::common_dir(cwd);
    let Some((root, words)) = from_hook(raw) else {
        return inbox::keep_unread(dir.as_deref(), raw);
    };
    let Some(words) = words else {
        return;
    };
    let session = field(&root, "session_id")
        .and_then(shown)
        .unwrap_or_default();
    let line = inbox::line(&session, &text::now_utc(), &words, "hook");
    let stored = dir.as_ref().is_some_and(|d| inbox::store(d, &line).is_ok());
    if !stored {
        inbox::keep(dir.as_deref(), &line);
    }
}

pub fn run() {
    let mut raw = Vec::new();
    let _ = std::io::stdin().lock().read_to_end(&mut raw);
    let here = std::env::current_dir().unwrap_or_default();
    capture(&here, &String::from_utf8_lossy(&raw));
}
