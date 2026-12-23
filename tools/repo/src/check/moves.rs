use super::Problem;
use super::git::{self, Change};
use super::header;
use super::kinds::{Kind, Kinds};
use super::retold;
use crate::settings::Places;
use regex::Regex;
use serde::Deserialize;
use std::path::Path;
use std::sync::LazyLock;

pub struct Move<'a> {
    pub base: &'a str,
    pub from: &'a str,
    pub to: &'a str,
    pub trailer: bool,
}

#[derive(Deserialize)]
struct Older {
    places: Option<Places>,
}

fn older_kinds(commit: &str) -> Option<Kinds> {
    let text = git::show(commit, crate::settings::SETTINGS_PATH)?;
    let older: Older = serde_yaml_ng::from_str(&text).ok()?;
    older.places.as_ref().map(Kinds::new)
}

fn read(path: &str) -> String {
    std::fs::read_to_string(Path::new(path)).unwrap_or_default()
}

fn request_changed(m: &Move) -> Option<&'static str> {
    let oldest = git::show(m.base, m.from)
        .or_else(|| git::show("HEAD", m.from))
        .unwrap_or_default();
    let now = read(m.to);
    if header::body(&now) != header::body(&oldest) {
        return Some("a request moved with a change to the owner's words; they move byte for byte");
    }
    let last = git::show("HEAD", m.from)?;
    (header::without_links(&last) != header::without_links(&now))
        .then_some("a request's header changed on a move beyond its links")
}

fn move_problem(kinds: &Kinds, m: &Move) -> Option<String> {
    if kinds.of(m.to) == Some(Kind::Request)
        && let Some(message) = request_changed(m)
    {
        return Some(message.to_owned());
    }
    (git::in_head(m.from) && !m.trailer).then(|| {
        format!(
            "moved to {} without a Tree-Move: line in the commit message",
            m.to
        )
    })
}

fn with_status(changes: &[Change], status: &str) -> Vec<String> {
    git::unique(
        changes
            .iter()
            .filter(|(s, _)| s == status)
            .map(|(_, p)| p.clone()),
    )
}

static NUMBERED: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\d{4}-\d{2}-\d{2}-)\d+-").expect("pattern"));

static ADR_NAME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:adr-|0*)([1-9]\d*)-").expect("pattern"));

fn basename(path: &str, kind: Kind) -> String {
    let name = path.rsplit('/').next().unwrap_or(path);
    if kind == Kind::Adr {
        return ADR_NAME.replace(name, "adr-$1-").into_owned();
    }
    NUMBERED.replace(name, "$1").into_owned()
}

fn absorbed(base: &str, from: &str, added: &[String], kinds: &Kinds) -> bool {
    let old = git::show(base, from)
        .or_else(|| git::show("HEAD", from))
        .unwrap_or_default();
    let words = header::body(&old);
    added
        .iter()
        .filter(|a| kinds.of(a) == Some(Kind::Request))
        .any(|a| header::body(&read(a)).contains(words))
}

#[derive(Clone, Copy)]
struct Gone<'a> {
    base: &'a str,
    trailer: bool,
    added: &'a [String],
    from: &'a str,
    kind: Kind,
}

fn header_id(text: &str, key: &str) -> Option<String> {
    let found = Regex::new(&format!(r#"(?m)^{key}: "?([^"\n]+)"?\s*$"#)).ok()?;
    let head = header::split(text).0;
    Some(found.captures(head)?[1].to_owned())
}

fn word_renamed(base: &str, from: &str, added: &[String], kinds: &Kinds) -> bool {
    let old = git::show(base, from)
        .or_else(|| git::show("HEAD", from))
        .and_then(|text| header_id(&text, "id"));
    let Some(old) = old else {
        return false;
    };
    added
        .iter()
        .filter(|a| kinds.of(a) == Some(Kind::Task))
        .any(|a| header_id(&read(a), "alias").is_some_and(|alias| alias == old))
}

fn verdict(current: &Kinds, gone: &Gone) -> Option<String> {
    let Gone {
        base,
        trailer,
        added,
        from,
        kind,
    } = *gone;
    let to = added
        .iter()
        .find(|a| current.of(a) == Some(kind) && basename(a, kind) == basename(from, kind));
    match to {
        None if trailer && kind == Kind::Request && absorbed(base, from, added, current) => None,
        None if trailer && kind == Kind::Task && word_renamed(base, from, added, current) => None,
        None if kind == Kind::Adr && retold::to_template(base, from, added) => {
            (git::in_head(from) && !trailer).then(|| kind.gone().to_owned())
        }
        None => Some(kind.gone().to_owned()),
        Some(to) => move_problem(
            current,
            &Move {
                base,
                from,
                to,
                trailer,
            },
        ),
    }
}

pub fn check(current: &Kinds, base: &str, all: &[Change], trailer: bool) -> Vec<Problem> {
    let older: Vec<Kinds> = [older_kinds(base), older_kinds("HEAD")]
        .into_iter()
        .flatten()
        .collect();
    let before = |path: &str| {
        older
            .iter()
            .chain(std::iter::once(current))
            .find_map(|k| k.of(path))
    };
    let added = with_status(all, "A");
    with_status(all, "D")
        .into_iter()
        .filter_map(|from| {
            let kind = before(&from)?;
            let gone = Gone {
                base,
                trailer,
                added: &added,
                from: &from,
                kind,
            };
            let message = verdict(current, &gone)?;
            Some(Problem {
                path: from,
                line: 0,
                check: "S-9",
                message,
            })
        })
        .collect()
}
