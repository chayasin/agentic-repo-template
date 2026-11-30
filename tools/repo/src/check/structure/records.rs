use crate::check::Repo;
use std::collections::HashMap;

#[derive(Default)]
pub struct Rec {
    rows: Vec<(String, i64, String)>,
}

impl Rec {
    pub fn text(&self, key: &str) -> String {
        let row = self.rows.iter().find(|(k, i, _)| k == key && *i < 0);
        row.map(|r| r.2.clone()).unwrap_or_default()
    }

    pub fn number(&self, key: &str) -> f64 {
        let text = self.text(key);
        match text.trim() {
            "" => 0.0,
            plain => plain.parse().unwrap_or(f64::NAN),
        }
    }

    pub fn count(&self, key: &str) -> usize {
        let named = self.rows.iter().filter(|(k, _, _)| k == key);
        named.filter(|(_, i, v)| *i >= 0 || !v.is_empty()).count()
    }

    pub fn section(&self, name: &str) -> String {
        let key = format!("## {name}");
        let row = self.rows.iter().rev().find(|(k, _, _)| *k == key);
        row.map(|r| r.2.clone()).unwrap_or_default()
    }

    pub fn lines(&self) -> usize {
        self.text("lines").parse().unwrap_or(0)
    }
}

pub struct Records {
    list: Vec<(String, Rec)>,
    at: HashMap<String, usize>,
}

fn rows_under(repo: &Repo, folder: &str, into: &mut HashMap<String, Rec>) {
    let from = format!("{}/", super::shared::bare(folder));
    let to = format!("{}0", super::shared::bare(folder));
    let sql = "SELECT path, key, idx, value FROM fields WHERE path >= ?1 AND path < ?2 ORDER BY path, rowid";
    let Ok(mut statement) = repo.db.prepare(sql) else {
        return;
    };
    let rows = statement.query_map([from, to], |r| {
        Ok((r.get::<_, String>(0)?, (r.get(1)?, r.get(2)?, r.get(3)?)))
    });
    for (path, row) in rows.into_iter().flatten().flatten() {
        into.entry(path).or_default().rows.push(row);
    }
}

impl Records {
    pub fn load(repo: &Repo) -> Self {
        let places = &repo.settings.places;
        let mut found = HashMap::new();
        for folder in [&places.tasks, &places.sessions, &places.questions] {
            rows_under(repo, folder, &mut found);
        }
        let mut list = Vec::new();
        for entry in &repo.tree.files {
            let rec = found
                .remove(&entry.path)
                .filter(|_| entry.path.ends_with(".md"));
            if let Some(rec) = rec {
                list.push((entry.path.clone(), rec));
            }
        }
        let at = list
            .iter()
            .enumerate()
            .map(|(i, (p, _))| (p.clone(), i))
            .collect();
        Self { list, at }
    }

    pub fn get(&self, path: &str) -> Option<&Rec> {
        self.at.get(path).map(|i| &self.list[*i].1)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &Rec)> {
        self.list.iter().map(|(p, r)| (p.as_str(), r))
    }
}
