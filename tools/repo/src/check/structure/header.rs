use regex::Regex;
use serde_yaml_ng::Value;
use std::sync::LazyLock;

static HEADER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)\A---\n(.*?)\n---\n").expect("re"));

pub struct Header<'a> {
    fields: Value,
    pub body: &'a str,
}

fn scalar(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        _ => String::new(),
    }
}

pub fn read(text: &str) -> Header<'_> {
    let Some(found) = HEADER.captures(text) else {
        return Header {
            fields: Value::Null,
            body: text,
        };
    };
    let fields = serde_yaml_ng::from_str(&found[1]).unwrap_or(Value::Null);
    let end = found.get(0).map_or(0, |m| m.end());
    Header {
        fields,
        body: &text[end..],
    }
}

impl Header<'_> {
    pub fn text(&self, key: &str) -> String {
        self.fields.get(key).map(scalar).unwrap_or_default()
    }

    pub fn sequence(&self, key: &str) -> Vec<String> {
        match self.fields.get(key) {
            Some(Value::Sequence(items)) => items.iter().map(scalar).collect(),
            _ => Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_header_gives_its_fields_and_the_body_after_it() {
        let h = read("---\nid: D-1\norder: 2\namends: [A, B]\nnote: x\n---\n# T\n");
        assert_eq!(h.text("id"), "D-1");
        assert_eq!(h.sequence("amends"), vec!["A", "B"]);
        assert_eq!(h.body, "# T\n");
        assert_eq!(h.text("gone"), "");
    }

    #[test]
    fn no_header_leaves_the_whole_text_as_the_body() {
        let h = read("# T\n");
        assert_eq!(h.body, "# T\n");
    }
}
