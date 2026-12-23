mod index;
pub mod show;

use regex::Regex;
use std::sync::LazyLock;

pub use index::insert;

pub const STATES: [&str; 3] = ["wanted", "met", "dropped"];
pub const KINDS: [&str; 5] = ["added", "changed", "dropped", "restored", "met"];

static EVENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^- (\d{4}-\d{2}-\d{2}) · ((?:R|msg)-\d{8}-\d+) · ([a-z]+) · (.*)$").expect("re")
});

static AREA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[a-z0-9][a-z0-9-]*$").expect("re"));
static TAKEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(readme|rq(-by-(area|date)(-\d+)?)?|.*-list-\d+)$").expect("re")
});

pub fn area_problem(area: &str) -> Option<String> {
    if !AREA.is_match(area) {
        return Some(format!("the area {area} is not lowercase kebab-case"));
    }
    let name = format!("{area}.md");
    (TAKEN.is_match(area) || crate::filing::file().is_match(&name)).then(|| {
        format!("the area {area} is shaped like a record file or a generated list page; name it otherwise")
    })
}

#[derive(Debug, PartialEq)]
pub struct Event {
    pub date: String,
    pub request: String,
    pub kind: String,
    pub words: String,
}

pub fn events(history: &str) -> Vec<Event> {
    history
        .lines()
        .filter_map(|line| {
            let c = EVENT.captures(line)?;
            Some(Event {
                date: c[1].into(),
                request: c[2].into(),
                kind: c[3].into(),
                words: c[4].into(),
            })
        })
        .collect()
}

pub fn line(e: &Event) -> String {
    let words = e.words.split_whitespace().collect::<Vec<_>>().join(" ");
    format!("- {} · {} · {} · {words}", e.date, e.request, e.kind)
}

pub fn state_after(kind: &str) -> Option<&'static str> {
    match kind {
        "added" | "changed" | "restored" => Some("wanted"),
        "met" => Some("met"),
        "dropped" => Some("dropped"),
        _ => None,
    }
}

pub fn request_date(id: &str) -> Option<String> {
    let stamp = crate::messages::day_of(id)?;
    Some(format!("{}-{}-{}", &stamp[..4], &stamp[4..6], &stamp[6..]))
}

pub fn number_of(file: &str) -> Option<u64> {
    crate::filing::number(file)
}

pub fn history_of(text: &str) -> &str {
    text.split_once("\n## History\n").map_or("", |(_, h)| h)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_event_line_round_trips_and_a_request_names_its_date() {
        let text = "- 2026-11-30 · R-20261130-4 · added · An Export button\nnot an event\n";
        let found = events(text);
        assert_eq!(found.len(), 1);
        assert_eq!(line(&found[0]), text.lines().next().expect("line"));
        assert_eq!(request_date("R-20261130-4").as_deref(), Some("2026-11-30"));
        assert_eq!(
            request_date("msg-20261130-4").as_deref(),
            Some("2026-11-30")
        );
        let new = "- 2026-11-30 · msg-20261130-4 · added · A button\n";
        assert_eq!(events(new).len(), 1);
        assert_eq!(state_after("restored"), Some("wanted"));
        assert_eq!(number_of("a/rq-12-x.md"), Some(12));
    }

    #[test]
    fn an_area_is_kebab_case_and_not_a_file_or_list_page_name() {
        assert_eq!(area_problem("report"), None);
        assert_eq!(area_problem("list-it"), None);
        assert_eq!(area_problem("my-rq"), None);
        for bad in [
            "Bad Area",
            "readme",
            "req-9-x",
            "feat-2-a",
            "rq-by-area",
            "rq-by-date",
            "rq-by-area-2",
            "rq",
            "report-list-1",
        ] {
            assert!(area_problem(bad).is_some(), "{bad}");
        }
    }
}
