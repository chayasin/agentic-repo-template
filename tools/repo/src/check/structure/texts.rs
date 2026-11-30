use super::shared::starts_with_any;
use crate::check::Repo;
use rayon::prelude::*;
use std::collections::{HashMap, HashSet};
use std::fs;

pub struct Texts {
    list: Vec<(String, String)>,
    at: HashMap<String, usize>,
}

const RECORDS: &str = "f.kind IN ('task', 'session', 'question')";

fn candidates(repo: &Repo, requests: &str) -> HashSet<String> {
    let mentions = "(s.body LIKE '%§%' OR s.body LIKE '%rule %' OR s.heading LIKE '%§%' OR s.heading LIKE '%rule %')";
    let sql = format!(
        "SELECT s.path FROM sections s JOIN files f ON f.path = s.path WHERE (s.path LIKE ?1 OR {RECORDS}) AND {mentions}
         UNION SELECT l.path FROM links l JOIN files t ON t.path = l.target JOIN files f ON f.path = l.path WHERE t.status = 'superseded' AND {RECORDS}"
    );
    let found = repo.db.prepare(&sql).and_then(|mut s| {
        s.query_map([format!("{requests}/%")], |r| r.get::<_, String>(0))?
            .collect()
    });
    found.unwrap_or_default()
}

fn needs_text(repo: &Repo, path: &str) -> bool {
    let s = &repo.settings.structure;
    let words = !s.retired_words.words.is_empty();
    !starts_with_any(path, &s.status_exempt.no_status)
        || (words && !starts_with_any(path, &s.retired_words.exempt_paths))
}

impl Texts {
    pub fn load(repo: &Repo) -> Self {
        let requests = super::shared::bare(&repo.settings.places.requests);
        let prefix = format!("{requests}/");
        let records = repo.records();
        let mut extra = candidates(repo, requests);
        extra.extend(
            records
                .iter()
                .filter(|(p, _)| needs_text(repo, p))
                .map(|(p, _)| p.to_string()),
        );
        let paths: Vec<&str> = repo
            .tree
            .files
            .iter()
            .map(|e| e.path.as_str())
            .filter(|p| p.ends_with(".md") && !repo.settings.is_owner(p))
            .filter(|p| !(p.starts_with(&prefix) || records.get(p).is_some()) || extra.contains(*p))
            .collect();
        let list: Vec<(String, String)> = paths
            .par_iter()
            .filter_map(|p| Some((p.to_string(), fs::read_to_string(repo.root.join(p)).ok()?)))
            .collect();
        let at = list
            .iter()
            .enumerate()
            .map(|(i, (p, _))| (p.clone(), i))
            .collect();
        Self { list, at }
    }

    pub fn get(&self, path: &str) -> Option<&str> {
        self.at.get(path).map(|i| self.list[*i].1.as_str())
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        self.list.iter().map(|(p, t)| (p.as_str(), t.as_str()))
    }
}
