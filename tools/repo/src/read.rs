use crate::code::{Code, Import, Symbol, read_code};
use crate::fields::{Field, record_fields};
use crate::markdown::{Link, Section, read_doc};
use regex::Regex;
use std::sync::LazyLock;

pub struct Mention {
    pub id: String,
    pub line: usize,
}

pub struct Parsed {
    pub path: String,
    pub kind: String,
    pub title: String,
    pub status: String,
    pub hash: i64,
    pub mtime: i64,
    pub size: i64,
    pub sections: Vec<Section>,
    pub links: Vec<Link>,
    pub mentions: Vec<Mention>,
    pub defines: Vec<Mention>,
    pub symbols: Vec<Symbol>,
    pub imports: Vec<Import>,
    pub fields: Vec<Field>,
}

static ID: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(?:ADR-\d{4}|TT-\d+|DC-\d+|[DBLQS]-\d+)\b").expect("re"));
static HEADER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)\A---\n(.*?)\n---\n").expect("re"));
static OWN_ID: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:[A-Z]-\d+|ADR-\d{4})$").expect("re"));

fn mentions(text: &str) -> Vec<Mention> {
    let mut found = Vec::new();
    for (i, line) in text.split('\n').enumerate() {
        let mut seen: Vec<&str> = Vec::new();
        for m in ID.find_iter(line) {
            if !seen.contains(&m.as_str()) {
                seen.push(m.as_str());
                found.push(Mention {
                    id: m.as_str().into(),
                    line: i + 1,
                });
            }
        }
    }
    found
}

fn header_field(text: &str, key: &str) -> String {
    let Some(block) = HEADER.captures(text) else {
        return String::new();
    };
    let Ok(value) = serde_yaml_ng::from_str::<serde_yaml_ng::Value>(&block[1]) else {
        return String::new();
    };
    value
        .get(key)
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string()
}

fn code_section(path: &str, text: &str) -> Section {
    let name = path.rsplit('/').next().unwrap_or(path).to_string();
    Section {
        heading: name,
        line: 1,
        end_line: text.split('\n').count(),
        body: text.into(),
    }
}

pub struct Source<'a> {
    pub path: &'a str,
    pub kind: String,
    pub text: &'a str,
    pub stat: (i64, i64),
}

struct Content {
    title: String,
    status: String,
    sections: Vec<Section>,
    links: Vec<Link>,
}

fn doc_content(text: &str) -> Content {
    let doc = read_doc(text);
    let title = if doc.title.is_empty() {
        header_field(text, "summary")
    } else {
        doc.title
    };
    let sections = doc
        .sections
        .into_iter()
        .map(|mut s| {
            if s.heading.is_empty() {
                s.heading.clone_from(&title);
            }
            s
        })
        .collect();
    let status = ["status", "state"]
        .map(|key| header_field(text, key))
        .into_iter()
        .chain([doc.status])
        .find(|s| !s.is_empty())
        .unwrap_or_default();
    Content {
        title,
        status,
        sections,
        links: doc.links,
    }
}

fn code_content(path: &str, text: &str) -> Content {
    let name = path.rsplit('/').next().unwrap_or(path).to_string();
    Content {
        title: name,
        status: String::new(),
        sections: vec![code_section(path, text)],
        links: Vec::new(),
    }
}

fn defines_of(text: &str) -> Vec<Mention> {
    let id = header_field(text, "id");
    if OWN_ID.is_match(&id) {
        vec![Mention { id, line: 1 }]
    } else {
        Vec::new()
    }
}

pub fn parse(source: &Source) -> Parsed {
    let Source {
        path,
        kind,
        text,
        stat,
    } = source;
    let (content, code) = if path.ends_with(".md") {
        (doc_content(text), Code::default())
    } else {
        (code_content(path, text), read_code(path, text))
    };
    Parsed {
        path: (*path).into(),
        kind: kind.clone(),
        title: content.title,
        status: content.status,
        hash: xxhash_rust::xxh3::xxh3_64(text.as_bytes()).cast_signed(),
        mtime: stat.0,
        size: stat.1,
        sections: content.sections,
        links: content.links,
        mentions: mentions(text),
        defines: defines_of(text),
        symbols: code.symbols,
        imports: code.imports,
        fields: record_fields(kind, text),
    }
}
