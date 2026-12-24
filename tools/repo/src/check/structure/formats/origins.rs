use super::front;
use super::requests;
use crate::check::Repo;
use crate::messages;
use regex::Regex;
use serde_json::Value;
use std::collections::HashSet;
use std::sync::LazyLock;

static MESSAGE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(msg|R)-[0-9]{8}-[1-9][0-9]*$").expect("re"));
static OLD_REQUEST_FILE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[0-9]{4}-[0-9]{2}-[0-9]{2}-continue-[0-9]+$").expect("re"));

pub struct Recorded(HashSet<(String, u64)>);

fn key(id: &str) -> Option<(String, u64)> {
    messages::split(id).map(|(day, n)| (day.to_owned(), n))
}

fn written(value: &Value) -> String {
    value
        .as_str()
        .map_or_else(|| value.to_string(), str::to_owned)
}

pub fn named(text: &str) -> Vec<String> {
    let Some(Ok(head)) = front::split(text).map(|f| f.head) else {
        return Vec::new();
    };
    match head.get("from") {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::Array(items)) => items.iter().map(written).collect(),
        Some(other) => vec![written(other)],
    }
}

impl Recorded {
    pub fn read(repo: &Repo) -> Self {
        let all = requests::messages(repo);
        Self(all.iter().filter_map(|m| key(&m.id)).collect())
    }

    fn holds(&self, id: &str) -> bool {
        MESSAGE.is_match(id) && key(id).is_some_and(|k| self.0.contains(&k))
    }

    pub fn fault(&self, id: &str, moved: bool) -> Option<String> {
        if self.holds(id) || (moved && OLD_REQUEST_FILE.is_match(id)) {
            return None;
        }
        Some(if MESSAGE.is_match(id) {
            format!("from names {id}, which is no message on record")
        } else {
            format!("from names {id:?}, which is no owner's message ID and no retro task's ID")
        })
    }
}
