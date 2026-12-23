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

fn tab_cell(cell: ValueRef) -> String {
    let text = match cell {
        ValueRef::Null => return String::new(),
        ValueRef::Text(t) => String::from_utf8_lossy(t).into_owned(),
        ValueRef::Blob(b) => format!("<{} bytes>", b.len()),
        other => value(other),
    };
    tab_text(&text)
}

fn tab_text(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace('\t', "\\t")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
}

fn json_row(names: &[String], cells: &[ValueRef]) -> String {
    let parts: Vec<String> = cells
        .iter()
        .zip(names)
        .map(|(c, n)| format!("{}:{}", quoted(n), value(*c)))
        .collect();
    format!("{{{}}}", parts.join(","))
}

fn select(db: &Connection, statement: &str, json: bool) -> rusqlite::Result<Vec<String>> {
    let mut prepared = db.prepare(statement)?;
    let names: Vec<String> = prepared
        .column_names()
        .iter()
        .map(|n| (*n).to_owned())
        .collect();
    let mut rows = prepared.query([])?;
    let mut lines = Vec::new();
    if !json {
        let head: Vec<String> = names.iter().map(|n| tab_text(n)).collect();
        lines.push(head.join("\t"));
    }
    while let Some(row) = rows.next()? {
        let cells: Vec<ValueRef> = (0..names.len())
            .map(|i| row.get_ref(i))
            .collect::<rusqlite::Result<_>>()?;
        let line = if json {
            json_row(&names, &cells)
        } else {
            let shown: Vec<String> = cells.into_iter().map(tab_cell).collect();
            shown.join("\t")
        };
        lines.push(line);
    }
    Ok(lines)
}

pub fn sql(db: &Connection, statement: &str, json: bool) -> Result<Vec<String>, String> {
    if !READ_ONLY.is_match(statement) || statement.trim().trim_end_matches(';').contains(';') {
        return Err("sql is read-only: only select or with".into());
    }
    db.execute_batch("PRAGMA query_only = ON")
        .map_err(|e| e.to_string())?;
    let result = select(db, statement, json).map_err(|e| e.to_string());
    db.execute_batch("PRAGMA query_only = OFF")
        .map_err(|e| e.to_string())?;
    result
}
