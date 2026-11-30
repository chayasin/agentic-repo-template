use rusqlite::Connection;
use std::collections::HashMap;

#[derive(Default, Clone)]
pub struct Rec {
    pub path: String,
    one: HashMap<String, String>,
    many: HashMap<String, Vec<String>>,
}

impl Rec {
    pub fn file(&self) -> &str {
        self.path.rsplit('/').next().unwrap_or(&self.path)
    }

    pub fn rel(&self, folder: &str) -> &str {
        self.path
            .strip_prefix(folder)
            .and_then(|p| p.strip_prefix('/'))
            .unwrap_or(&self.path)
    }

    pub fn folder(&self) -> &str {
        self.path.rsplit_once('/').map_or("", |(f, _)| f)
    }

    pub fn text(&self, key: &str) -> String {
        self.one.get(key).cloned().unwrap_or_default()
    }

    pub fn has(&self, key: &str) -> bool {
        self.one.contains_key(key)
    }

    pub fn number(&self, key: &str) -> i64 {
        self.text(key).trim().parse().unwrap_or(0)
    }

    pub fn list(&self, key: &str) -> Vec<String> {
        match (self.many.get(key), self.one.get(key)) {
            (Some(items), _) => items.clone(),
            (None, Some(one)) if !one.is_empty() => vec![one.clone()],
            _ => Vec::new(),
        }
    }

    pub fn array(&self, key: &str) -> Vec<String> {
        self.many.get(key).cloned().unwrap_or_default()
    }
}

#[cfg(test)]
impl Rec {
    pub fn with(mut self, key: &str, value: &str) -> Self {
        self.one.insert(key.into(), value.into());
        self
    }

    pub fn with_list(mut self, key: &str, values: &[&str]) -> Self {
        let items = values.iter().map(|v| (*v).to_string()).collect();
        self.many.insert(key.into(), items);
        self
    }
}

pub fn named(path: &str) -> Rec {
    Rec {
        path: path.into(),
        ..Rec::default()
    }
}

pub fn load(db: &Connection, kind: &str) -> rusqlite::Result<Vec<Rec>> {
    let mut statement = db.prepare(
        "SELECT x.path, x.key, x.idx, x.value FROM fields x JOIN files f ON f.path = x.path WHERE f.kind = ?1 ORDER BY x.path, x.idx",
    )?;
    let rows = statement.query_map([kind], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, i64>(2)?,
            r.get::<_, String>(3)?,
        ))
    })?;
    let mut found: Vec<Rec> = Vec::new();
    for row in rows {
        let (path, key, idx, value) = row?;
        if found.last().is_none_or(|r| r.path != path) {
            found.push(named(&path));
        }
        let rec = found.last_mut().expect("rec");
        if idx < 0 {
            rec.one.insert(key, value);
        } else {
            rec.many.entry(key).or_default().push(value);
        }
    }
    Ok(found)
}

pub fn of_kind(db: &Connection, kind: &str, folder: &str) -> rusqlite::Result<Vec<Rec>> {
    let mut all = load(db, kind)?;
    all.retain(|r| r.folder() == folder);
    Ok(all)
}

pub fn within(db: &Connection, kind: &str, folder: &str) -> Result<Vec<Rec>, rusqlite::Error> {
    let mut all = load(db, kind)?;
    let prefix = format!("{folder}/");
    all.retain(|r| r.path.starts_with(&prefix));
    Ok(all)
}
