use crate::ledger::Event;
use rusqlite::Connection;
use std::collections::HashMap;

pub struct Req {
    pub path: String,
    pub id: String,
    pub state: String,
    pub area: String,
    pub events: Vec<Event>,
}

#[derive(Default)]
pub struct Task {
    pub path: String,
    pub id: String,
    pub state: String,
    pub serves: Vec<String>,
    pub undoes: Vec<String>,
}

impl Task {
    pub fn is_open(&self) -> bool {
        ["open", "claimed", "blocked"].contains(&self.state.as_str())
    }
}

pub fn requirements(db: &Connection) -> rusqlite::Result<Vec<Req>> {
    let mut statement =
        db.prepare("SELECT path, id, state, area FROM requirements ORDER BY path")?;
    let rows = statement.query_map([], |r| {
        Ok(Req {
            path: r.get(0)?,
            id: r.get(1)?,
            state: r.get(2)?,
            area: r.get(3)?,
            events: Vec::new(),
        })
    })?;
    let mut found: Vec<Req> = rows.collect::<rusqlite::Result<_>>()?;
    let mut at: HashMap<String, usize> = HashMap::new();
    for (i, r) in found.iter().enumerate() {
        at.insert(r.path.clone(), i);
    }
    let sql = "SELECT path, date, request, kind, words FROM requirement_events ORDER BY path, idx";
    let mut statement = db.prepare(sql)?;
    let events = statement.query_map([], |r| {
        let event = Event {
            date: r.get(1)?,
            request: r.get(2)?,
            kind: r.get(3)?,
            words: r.get(4)?,
        };
        Ok((r.get::<_, String>(0)?, event))
    })?;
    for row in events {
        let (path, event) = row?;
        if let Some(i) = at.get(&path) {
            found[*i].events.push(event);
        }
    }
    Ok(found)
}

pub fn tasks(db: &Connection) -> rusqlite::Result<Vec<Task>> {
    let sql = "SELECT f.path, f.key, f.value FROM fields f JOIN files x ON x.path = f.path WHERE x.kind = 'task' AND f.key IN ('id', 'state', 'for', 'undoes') ORDER BY f.path";
    let mut statement = db.prepare(sql)?;
    let rows = statement.query_map([], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
        ))
    })?;
    let mut found: Vec<Task> = Vec::new();
    for row in rows {
        let (path, key, value) = row?;
        if found.last().is_none_or(|t| t.path != path) {
            found.push(Task {
                path,
                ..Task::default()
            });
        }
        let task = found.last_mut().expect("task");
        match key.as_str() {
            "id" => task.id = value,
            "state" => task.state = value,
            "for" => task.serves.push(value),
            _ => task.undoes.push(value),
        }
    }
    Ok(found)
}
