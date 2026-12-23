use super::Ids;
use rusqlite::Connection;

pub struct Record {
    pub id: String,
    pub alias: String,
    pub path: String,
}

impl Ids {
    pub fn forms(&self, db: &Connection, want: &str) -> Result<Vec<String>, String> {
        let mut forms = self.spellings(want);
        if let Some(found) = self.stored(db, want)? {
            let mut also = self.older_names(db, &found.id)?;
            also.extend([found.id, found.alias]);
            for form in also {
                if !form.is_empty() && !forms.contains(&form) {
                    forms.push(form);
                }
            }
        }
        Ok(forms)
    }

    fn older_names(&self, db: &Connection, id: &str) -> Result<Vec<String>, String> {
        let Some(n) = id.strip_prefix("tadr-") else {
            return Ok(Vec::new());
        };
        let name = format!("adr-{n}");
        let all = records(db).map_err(|e| e.to_string())?;
        if all.iter().any(|r| self.same(&r.id, &name)) {
            return Ok(Vec::new());
        }
        Ok(self.spellings(&name))
    }

    pub fn stored(&self, db: &Connection, want: &str) -> Result<Option<Record>, String> {
        let mut all = records(db).map_err(|e| e.to_string())?;
        let at = self.pick(want, &all, |r| (r.id.as_str(), r.alias.as_str()))?;
        Ok(at.map(|i| all.swap_remove(i)))
    }
}

fn records(db: &Connection) -> rusqlite::Result<Vec<Record>> {
    let sql = "SELECT x.value, COALESCE(a.value, ''), x.path FROM fields x LEFT JOIN fields a ON a.path = x.path AND a.key = 'alias' AND a.idx = -1 WHERE x.key = 'id' AND x.idx = -1 ORDER BY x.path";
    let mut statement = db.prepare_cached(sql)?;
    let rows = statement.query_map([], |r| {
        Ok(Record {
            id: r.get(0)?,
            alias: r.get(1)?,
            path: r.get(2)?,
        })
    })?;
    rows.collect()
}
