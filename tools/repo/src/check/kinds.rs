use crate::settings::Places;
use regex::Regex;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Request,
    Adr,
    Task,
    Session,
}

impl Kind {
    pub fn gone(self) -> &'static str {
        match self {
            Kind::Request => "the owner's words in a request changed or went; they never change",
            Kind::Adr => "an ADR went; supersede it instead",
            Kind::Task => "a task went or moved; a task's file stays, so drop it instead",
            Kind::Session => "a session went or moved; the log is kept",
        }
    }
}

pub struct Kinds(Vec<(Kind, Regex)>);

fn under(folder: &str, rest: &str) -> Regex {
    let bare = regex::escape(folder.trim_end_matches('/'));
    Regex::new(&format!("^{bare}/{rest}")).expect("pattern")
}

impl Kinds {
    pub fn new(places: &Places) -> Self {
        Self(vec![
            (
                Kind::Request,
                under(&places.requests, "([0-9]{4}/[0-9]{2}/)?[0-9]{4}-"),
            ),
            (
                Kind::Adr,
                under(
                    &places.adrs,
                    "([0-9]{4}-|[0-9]{4}/[0-9]{2}/([0-9]{2}/)?adr-[0-9]+-|template/tadr-[0-9]+-)",
                ),
            ),
            (Kind::Task, under(&places.tasks, "(?:.+/)?[a-z]+-[0-9]+-")),
            (
                Kind::Session,
                under(
                    &places.sessions,
                    "([0-9]{4}-[0-9]{2}|[0-9]{4}/[0-9]{2})/[0-9]{4}-",
                ),
            ),
        ])
    }

    pub fn of(&self, path: &str) -> Option<Kind> {
        self.0
            .iter()
            .find(|(_, pattern)| pattern.is_match(path))
            .map(|(kind, _)| *kind)
    }
}
