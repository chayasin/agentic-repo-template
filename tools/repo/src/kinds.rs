use crate::settings::{SETTINGS_PATH, Settings};
use regex::Regex;

const ADR: &str = r"(?:\d{4}-|\d{4}/\d{2}/(?:\d{2}/)?adr-\d+-|template/tadr-\d+-)";

pub struct Kinds(Vec<(String, Regex)>);

fn bare(place: &str) -> String {
    regex::escape(place.trim_end_matches('/'))
}

fn under(place: &str, rest: &str) -> String {
    format!(r"^{}/{rest}", bare(place))
}

fn named(place: &str) -> String {
    under(place, r"[a-z][a-z0-9-]*\.md$")
}

fn registries(p: &crate::settings::Places) -> [(&'static str, String); 4] {
    [
        ("role", named(p.roles_folder())),
        ("task-kind", named(p.kinds_folder())),
        ("area", named(p.areas_folder())),
        (
            "chapter",
            under(p.history_folder(), r"\d{2}-[a-z0-9-]+\.md$"),
        ),
    ]
}

impl Kinds {
    pub fn new(settings: &Settings) -> Self {
        let worded = format!(r"(?:.+/)?{}-\d+-", crate::filing::word_pattern());
        let tasks = r"(?:.+/)?[a-z][a-z0-9]*-\d+-";
        let p = &settings.places;
        let mut patterns = vec![
            ("settings", format!("^{}$", regex::escape(SETTINGS_PATH))),
            ("request", under(&p.requests, r"(?:.+/)?\d{4}-")),
            ("adr", under(&p.adrs, ADR)),
            ("session", under(&p.sessions, r".+/\d{4}-")),
            ("question", under(&p.questions, &worded)),
            ("task", under(&p.tasks, tasks)),
            ("requirement", under(&p.requirements, &worded)),
            ("reference", under(&p.reference, "")),
            ("contract", r"^(tools/repo/)?(docs/)?contracts/".to_string()),
        ];
        patterns.extend(registries(p));
        let owners: Vec<String> = settings
            .owner_paths
            .paths
            .iter()
            .map(|o| under(o, ""))
            .collect();
        patterns.extend(owners.iter().map(|o| ("owner", o.clone())));
        patterns.extend([
            ("agents", r"^.+/AGENTS\.md$".to_string()),
            ("test", r"(\.test\.tsx?|_test\.rs)$".to_string()),
            ("code", r"\.(tsx?|rs|json)$".to_string()),
            ("map", r"(^|/)README\.md$".to_string()),
            ("doc", r"\.md$".to_string()),
        ]);
        Self(
            patterns
                .into_iter()
                .map(|(k, p)| (k.to_string(), Regex::new(&p).expect("kind")))
                .collect(),
        )
    }

    pub fn signature(&self) -> String {
        let parts: Vec<String> = self.0.iter().map(|(k, re)| format!("{k}={re}")).collect();
        parts.join(" ")
    }

    pub fn of(&self, path: &str) -> String {
        self.0
            .iter()
            .find(|(_, re)| re.is_match(path))
            .map_or("other", |(k, _)| k.as_str())
            .to_string()
    }
}
