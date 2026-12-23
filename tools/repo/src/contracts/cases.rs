use serde_json::Value;

pub const HEADER: [&str; 4] = ["case", "path", "value", "expect"];

pub struct Case {
    pub name: String,
    pub line: usize,
    pub accepted: bool,
    pub rows: Vec<(String, Option<Value>)>,
}

fn cell<'a>(cells: &[&'a str], i: usize) -> &'a str {
    cells.get(i).copied().unwrap_or("")
}

fn row(line: &str) -> Result<(&str, &str, Option<Value>, bool), String> {
    let cells: Vec<&str> = line.split('\t').collect();
    if cells.len() > HEADER.len() || cell(&cells, 0).is_empty() {
        return Err(format!("want {} cells, a case first", HEADER.join(", ")));
    }
    let value = match cell(&cells, 2) {
        "" => None,
        text => Some(serde_json::from_str(text).map_err(|e| format!("value not JSON: {e}"))?),
    };
    let accepted = match cell(&cells, 3) {
        "" | "refused" => false,
        "accepted" => true,
        other => return Err(format!("expect is accepted or refused, not {other}")),
    };
    Ok((cells[0], cell(&cells, 1), value, accepted))
}

pub fn parse(text: &str) -> Result<Vec<Case>, String> {
    let mut lines = text.lines().enumerate();
    let head: Vec<&str> = lines
        .next()
        .map(|(_, l)| l.split('\t').collect())
        .unwrap_or_default();
    if head.len() < 3 || !HEADER.starts_with(&head) {
        return Err(format!("line 1: the header is {}", HEADER.join(", ")));
    }
    let mut cases: Vec<Case> = Vec::new();
    for (i, line) in lines.filter(|(_, l)| !l.trim().is_empty()) {
        let (name, path, value, accepted) =
            row(line).map_err(|e| format!("line {}: {e}", i + 1))?;
        let at = match cases.iter().position(|c| c.name == name) {
            Some(at) => at,
            None => {
                cases.push(Case {
                    name: name.to_owned(),
                    line: i + 1,
                    accepted,
                    rows: Vec::new(),
                });
                cases.len() - 1
            }
        };
        cases[at].accepted |= accepted;
        cases[at].rows.push((path.to_owned(), value));
    }
    Ok(cases)
}

fn step<'a>(here: &'a mut Value, key: &str) -> Option<&'a mut Value> {
    match here {
        Value::Object(map) => map.get_mut(key),
        Value::Array(items) => items.get_mut(key.parse::<usize>().ok()?),
        _ => None,
    }
}

fn marked<'a>(
    here: &Value,
    path: &str,
    last: &'a str,
    has_value: bool,
) -> Option<Result<&'a str, String>> {
    let (adds, key) = match last.strip_prefix('+') {
        Some(key) => (true, key),
        None => (false, last),
    };
    let present = match here {
        Value::Object(map) => map.contains_key(key),
        Value::Array(items) => key.parse::<usize>().is_ok_and(|i| i < items.len()),
        _ => return None,
    };
    Some(match (adds, present, has_value) {
        (true, true, _) => Err(format!(
            "{key:?} is already in the example; drop the + from {path:?}"
        )),
        (true, false, false) => Err(format!("{path:?} adds, so it needs a value")),
        (false, false, _) => Err(format!(
            "no {key:?} in the example at {path:?}; a key the case adds is marked +{key}"
        )),
        _ => Ok(key),
    })
}

fn put(doc: &mut Value, path: &str, value: Option<&Value>) -> Result<(), String> {
    let nowhere = || format!("no place {path:?} in the example to change");
    let (parents, last) = path.rsplit_once('.').unwrap_or(("", path));
    let mut here = doc;
    for key in parents.split('.').filter(|_| !parents.is_empty()) {
        here = step(here, key).ok_or_else(nowhere)?;
    }
    let key = marked(here, path, last, value.is_some()).ok_or_else(nowhere)??;
    match (here, value) {
        (Value::Object(map), Some(v)) => drop(map.insert(key.to_owned(), v.clone())),
        (Value::Object(map), None) => drop(map.remove(key)),
        (Value::Array(items), value) => {
            let i = key.parse::<usize>().map_err(|_| nowhere())?;
            match value {
                Some(v) if i < items.len() => items[i] = v.clone(),
                Some(v) if i == items.len() => items.push(v.clone()),
                None => drop(items.remove(i)),
                _ => return Err(nowhere()),
            }
        }
        _ => return Err(nowhere()),
    }
    Ok(())
}

pub fn apply(example: &Value, case: &Case) -> Result<Value, String> {
    let mut doc = example.clone();
    for (path, value) in &case.rows {
        match (path.is_empty(), value) {
            (true, Some(v)) => doc = v.clone(),
            (true, None) => return Err(format!("no place {path:?} in the example to change")),
            (false, value) => put(&mut doc, path, value.as_ref())?,
        }
    }
    Ok(doc)
}
