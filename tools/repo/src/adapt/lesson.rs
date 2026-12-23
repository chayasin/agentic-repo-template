use super::items::Item;
use crate::contracts::Judge;
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

static TAG: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^- (.+) \((lesson-[^;()]*); why: ([^;()]*); look again: ([^;()]*)\)$").expect("re")
});

pub const SCHEMA: &str = "repo-lesson";

pub struct Tag {
    pub id: String,
    pub text: String,
    pub why: Vec<String>,
    pub look_again: String,
}

impl Tag {
    pub fn value(&self) -> Value {
        json!({ "id": self.id, "text": self.text, "why": self.why, "lookAgain": self.look_again })
    }

    fn rows(&self) -> Vec<Item> {
        let mut rows = vec![
            Item::new("id", -1, &self.id),
            Item::new("text", -1, &self.text),
            Item::new("lookAgain", -1, &self.look_again),
        ];
        rows.extend(
            self.why
                .iter()
                .enumerate()
                .map(|(i, r)| Item::new("why", i as i64, r)),
        );
        rows
    }
}

pub fn tag(line: &str) -> Option<Tag> {
    let c = TAG.captures(line.trim_end())?;
    Some(Tag {
        id: c[2].to_owned(),
        text: c[1].to_owned(),
        why: c[3].split(", ").map(str::to_owned).collect(),
        look_again: c[4].to_owned(),
    })
}

pub fn parse(judge: &Judge, line: &str) -> Option<Vec<Item>> {
    let found = tag(line)?;
    let refused = judge.errors(SCHEMA, &found.value()).unwrap_or_default();
    refused.is_empty().then(|| found.rows())
}

pub fn in_file(judge: &Judge, text: &str) -> Vec<(usize, Vec<Item>)> {
    text.lines()
        .enumerate()
        .filter(|(_, l)| l.contains("(lesson-"))
        .filter_map(|(i, l)| Some((i + 1, parse(judge, l)?)))
        .collect()
}
