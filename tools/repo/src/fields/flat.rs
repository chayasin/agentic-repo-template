use super::{Field, field, scalar};
use serde_yaml_ng::{Mapping, Value};

struct Flat {
    deep: bool,
    found: Vec<Field>,
}

fn joined(prefix: &str, key: &str) -> String {
    if prefix.is_empty() {
        key.to_owned()
    } else {
        format!("{prefix}.{key}")
    }
}

fn entries(flat: &mut Flat, prefix: &str, map: &Mapping, (idx, level): (i64, usize)) {
    for (key, value) in map {
        let Some(key) = key.as_str() else { continue };
        flatten(flat, &joined(prefix, key), value, (idx, level));
    }
}

fn flatten(flat: &mut Flat, key: &str, value: &Value, (idx, level): (i64, usize)) {
    match value {
        Value::Mapping(map) if flat.deep || level < 2 => entries(flat, key, map, (idx, level + 1)),
        Value::Sequence(items) if idx == -1 => {
            for (item, i) in items.iter().zip(0..) {
                flatten(flat, key, item, (i, level));
            }
        }
        other => {
            if let Some(text) = scalar(other) {
                flat.found.push(field(key, idx, text));
            }
        }
    }
}

pub fn flattened(map: &Mapping, deep: bool) -> Vec<Field> {
    let mut flat = Flat {
        deep,
        found: Vec::new(),
    };
    entries(&mut flat, "", map, (-1, 1));
    flat.found
}

fn settings_fields(text: &str) -> Vec<Field> {
    match serde_yaml_ng::from_str::<Value>(text) {
        Ok(Value::Mapping(map)) => flattened(&map, true),
        _ => Vec::new(),
    }
}

pub fn file_fields(kind: &str, text: &str) -> Vec<Field> {
    match kind {
        "settings" => settings_fields(text),
        "role" | "task-kind" | "area" | "chapter" => super::header_only(text),
        "agents" => super::agents::fields(text),
        _ => super::record_fields(kind, text),
    }
}
