use regex::Regex;
use serde_yaml_ng::Value;
use std::sync::LazyLock;

pub type Fields = Vec<(String, Value)>;

pub struct Header {
    pub fields: Fields,
    pub body: String,
}

static BLOCK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)\A---\n(.*?)\n---\n").expect("re"));

pub fn read(text: &str) -> Header {
    let Some(found) = BLOCK.captures(text) else {
        return Header {
            fields: Vec::new(),
            body: text.to_owned(),
        };
    };
    let end = found.get(0).map_or(0, |m| m.end());
    let fields = match serde_yaml_ng::from_str::<Value>(&found[1]) {
        Ok(Value::Mapping(map)) => map
            .into_iter()
            .filter_map(|(k, v)| Some((k.as_str()?.to_owned(), v)))
            .collect(),
        _ => Vec::new(),
    };
    Header {
        fields,
        body: text[end..].to_owned(),
    }
}

pub fn text(value: &str) -> Value {
    Value::String(value.to_owned())
}

pub fn list() -> Value {
    Value::Sequence(Vec::new())
}

pub fn set(fields: &mut Fields, key: &str, value: Value) {
    match fields.iter_mut().find(|(k, _)| k == key) {
        Some(slot) => slot.1 = value,
        None => fields.push((key.to_owned(), value)),
    }
}

pub fn remove(fields: &mut Fields, key: &str) {
    fields.retain(|(k, _)| k != key);
}

pub fn strings(fields: &Fields, key: &str) -> Vec<String> {
    match fields.iter().find(|(k, _)| k == key) {
        Some((_, Value::Sequence(items))) => items
            .iter()
            .filter_map(|v| v.as_str().map(str::to_owned))
            .collect(),
        _ => Vec::new(),
    }
}

pub fn texts(values: &[String]) -> Value {
    Value::Sequence(values.iter().map(|v| text(v)).collect())
}

pub fn get(fields: &Fields, key: &str) -> String {
    match fields.iter().find(|(k, _)| k == key) {
        Some((_, Value::String(s))) => s.clone(),
        Some((_, Value::Number(n))) => number(n),
        _ => String::new(),
    }
}

fn number(n: &serde_yaml_ng::Number) -> String {
    if let Some(i) = n.as_i64() {
        return i.to_string();
    }
    match n.as_f64() {
        Some(f) if f.is_finite() && f.fract() == 0.0 && f.abs() < 1e21 => {
            format!("{}", f as i128)
        }
        Some(f) if f.is_finite() => f.to_string(),
        _ => "null".to_owned(),
    }
}

fn quote(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub fn json(value: &Value) -> String {
    match value {
        Value::Null => "null".to_owned(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => number(n),
        Value::String(s) => quote(s),
        Value::Sequence(items) => {
            let parts: Vec<String> = items.iter().map(json).collect();
            format!("[{}]", parts.join(","))
        }
        Value::Mapping(map) => {
            let parts: Vec<String> = map
                .iter()
                .map(|(k, v)| format!("{}:{}", quote(k.as_str().unwrap_or("")), json(v)))
                .collect();
            format!("{{{}}}", parts.join(","))
        }
        Value::Tagged(tagged) => json(&tagged.value),
    }
}

pub fn with_header(fields: &Fields, body: &str) -> String {
    let lines: Vec<String> = fields
        .iter()
        .map(|(key, value)| format!("{key}: {}", json(value)))
        .collect();
    format!("---\n{}\n---\n{body}", lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_header_is_written_as_json_values_in_order() {
        let fields: Fields = vec![
            ("id".into(), text("D-1")),
            ("order".into(), Value::from(2)),
            ("summary".into(), text("a \"q\" | b\tc → d")),
            ("led_to".into(), list()),
        ];
        assert_eq!(
            with_header(&fields, "body\n"),
            "---\nid: \"D-1\"\norder: 2\nsummary: \"a \\\"q\\\" | b\\tc → d\"\nled_to: []\n---\nbody\n"
        );
    }

    #[test]
    fn reading_keeps_order_and_set_and_remove_keep_places() {
        let read = read("---\nb: 1\na: \"x\"\nnext: 3\n---\nrest\n");
        let mut fields = read.fields;
        set(&mut fields, "a", text("y"));
        set(&mut fields, "z", text("end"));
        remove(&mut fields, "next");
        let keys: Vec<&str> = fields.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(keys, ["b", "a", "z"]);
        assert_eq!(get(&fields, "a"), "y");
        assert_eq!(read.body, "rest\n");
    }
}
