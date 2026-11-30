use crate::settings::Settings;
use regex::Regex;

pub struct Kinds(Vec<(String, Regex)>);

fn bare(place: &str) -> String {
    regex::escape(place.trim_end_matches('/'))
}

fn under(place: &str, rest: &str) -> String {
    format!(r"^{}/{rest}", bare(place))
}

impl Kinds {
    pub fn new(settings: &Settings) -> Self {
        let p = &settings.places;
        let mut patterns = vec![
            ("request", under(&p.requests, r"(?:.+/)?\d{4}-")),
            ("adr", under(&p.adrs, r"\d{4}-")),
            ("session", under(&p.sessions, r".+/\d{4}-")),
            ("question", under(&p.questions, r"(?:.+/)?q-\d+-")),
            ("task", under(&p.tasks, r"(?:.+/)?[a-z]-\d+-")),
            ("requirement", under(&p.requirements, r"(?:.+/)?rq-\d+-")),
            ("reference", under(&p.reference, "")),
            ("contract", r"^(docs/)?contracts/".to_string()),
        ];
        let owners: Vec<String> = settings
            .owner_paths
            .paths
            .iter()
            .map(|o| under(o, ""))
            .collect();
        patterns.extend(owners.iter().map(|o| ("owner", o.clone())));
        patterns.extend([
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

    pub fn of(&self, path: &str) -> String {
        self.0
            .iter()
            .find(|(_, re)| re.is_match(path))
            .map_or("other", |(k, _)| k.as_str())
            .to_string()
    }
}
