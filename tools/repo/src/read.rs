use crate::code::{Code, Import, Symbol, read_code};
use crate::fields::{Field, file_fields};
use crate::ids::{Family, Ids};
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

static CANDIDATE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b[A-Za-z]+-\d+(?:-\d+)?\b").expect("re"));
static FIXED: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:TT-\d+|DC-\d+|S-\d+)$").expect("re"));
static HEADER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)\A---\n(.*?)\n---\n").expect("re"));

fn is_record_id(ids: &Ids, text: &str) -> bool {
    ids.parse(text).is_some_and(|id| id.family != Family::Msg)
}

fn known_form<'a>(ids: &Ids, token: &'a str) -> Option<&'a str> {
    let fits = |t: &str| FIXED.is_match(t) || is_record_id(ids, t);
    if fits(token) {
        return Some(token);
    }
    let (short, _) = token.rsplit_once('-')?;
    (short.contains('-') && fits(short)).then_some(short)
}

fn mentions(text: &str, ids: &Ids) -> Vec<Mention> {
    let mut found = Vec::new();
    for (i, line) in text.split('\n').enumerate() {
        let mut seen: Vec<&str> = Vec::new();
        for id in CANDIDATE
            .find_iter(line)
            .filter_map(|m| known_form(ids, m.as_str()))
        {
            if !seen.contains(&id) {
                seen.push(id);
                found.push(Mention {
                    id: id.into(),
                    line: i + 1,
                });
            }
        }
    }
    found
}

pub fn header_field(text: &str, key: &str) -> String {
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
    pub ids: &'a Ids,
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

fn defines_of(text: &str, ids: &Ids) -> Vec<Mention> {
    let id = header_field(text, "id");
    if is_record_id(ids, &id) {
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
        ids,
    } = source;
    let (content, code) = if path.ends_with(".md") {
        (doc_content(text), Code::default())
    } else if path.ends_with(".yaml") {
        (code_content(path, text), Code::default())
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
        mentions: mentions(text, ids),
        defines: defines_of(text, ids),
        symbols: code.symbols,
        imports: code.imports,
        fields: file_fields(kind, text),
    }
}

#[cfg(test)]
mod tests;
