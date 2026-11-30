use regex::Regex;
use rusqlite::Connection;
use rusqlite::types::ValueRef;
use std::sync::LazyLock;

static READ_ONLY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^\s*(select|with)\b").expect("re"));

fn quoted(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c < ' ' => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn value(cell: ValueRef) -> String {
    match cell {
        ValueRef::Null => "null".into(),
        ValueRef::Integer(n) => n.to_string(),
        ValueRef::Real(x) if x.is_finite() => x.to_string(),
        ValueRef::Real(_) => "null".into(),
        ValueRef::Text(t) => quoted(&String::from_utf8_lossy(t)),
        ValueRef::Blob(b) => format!("\"<{} bytes>\"", b.len()),
    }
}

fn select(db: &Connection, statement: &str) -> rusqlite::Result<Vec<String>> {
    let mut prepared = db.prepare(statement)?;
    let names: Vec<String> = prepared.column_names().iter().map(|n| quoted(n)).collect();
    let mut rows = prepared.query([])?;
    let mut lines = Vec::new();
    while let Some(row) = rows.next()? {
        let cells: Vec<String> = (0..names.len())
            .map(|i| {
                row.get_ref(i)
                    .map(value)
                    .map(|v| format!("{}:{v}", names[i]))
            })
            .collect::<rusqlite::Result<_>>()?;
        lines.push(format!("{{{}}}", cells.join(",")));
    }
    Ok(lines)
}

pub fn sql(db: &Connection, statement: &str) -> Result<Vec<String>, String> {
    if !READ_ONLY.is_match(statement) || statement.trim().trim_end_matches(';').contains(';') {
        return Err("sql is read-only: only select or with".into());
    }
    db.execute_batch("PRAGMA query_only = ON")
        .map_err(|e| e.to_string())?;
    let result = select(db, statement).map_err(|e| e.to_string());
    db.execute_batch("PRAGMA query_only = OFF")
        .map_err(|e| e.to_string())?;
    result
}
