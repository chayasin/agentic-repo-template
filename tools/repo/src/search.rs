use crate::store::{TRIGRAM, WORDS};
use rusqlite::{Connection, params_from_iter};

pub struct Hit {
    pub path: String,
    pub line: i64,
    pub heading: String,
    pub snippet: String,
}

#[derive(Default)]
pub struct Filter {
    pub kind: Option<String>,
    pub status: Option<String>,
    pub under: Option<String>,
}

pub fn words_and_flags(args: &[String]) -> (String, &[String]) {
    match args.first() {
        Some(first) if !first.starts_with("--") => (first.clone(), &args[1..]),
        _ => (String::new(), args),
    }
}

const LIMIT: usize = 10;

fn latin_only(words: &str) -> bool {
    words
        .chars()
        .all(|c| c.is_ascii() || matches!(c, '\u{00C0}'..='\u{024F}'))
}

pub fn match_expression(words: &str, joiner: &str) -> String {
    let mut terms = Vec::new();
    let mut rest = words;
    while let Some(start) = rest.find(|c: char| !c.is_whitespace()) {
        rest = &rest[start..];
        let (term, tail) = if let Some(quoted) = rest.strip_prefix('"') {
            quoted.split_once('"').unwrap_or((quoted, ""))
        } else {
            rest.split_once(char::is_whitespace).unwrap_or((rest, ""))
        };
        let clean = term.replace('"', "");
        if !clean.is_empty() {
            terms.push(format!("\"{clean}\""));
        }
        rest = tail;
    }
    terms.join(joiner)
}

fn statement(table: &str, filter: &Filter) -> (String, Vec<String>) {
    let mut wheres = vec![format!("{table} MATCH ?")];
    let mut args = Vec::new();
    for (column, value) in [("f.kind", &filter.kind), ("f.status", &filter.status)] {
        if let Some(v) = value {
            wheres.push(format!("{column} = ?"));
            args.push(v.clone());
        }
    }
    if let Some(under) = &filter.under {
        wheres.push("substr(s.path, 1, length(?)) = ?".into());
        args.extend([under.clone(), under.clone()]);
    }
    let sql = format!(
        "SELECT s.path, s.line, s.heading, snippet({table}, -1, '[', ']', '…', 12)
         FROM {table} JOIN sections s ON s.id = {table}.rowid JOIN files f ON f.path = s.path
         WHERE {} ORDER BY bm25({table}, 2.0, 1.0) LIMIT {LIMIT}",
        wheres.join(" AND ")
    );
    (sql, args)
}

fn run(db: &Connection, words: &str, filter: &Filter, joiner: &str) -> rusqlite::Result<Vec<Hit>> {
    let expression = match_expression(words, joiner);
    if expression.is_empty() {
        return Ok(Vec::new());
    }
    let table = if latin_only(words) { WORDS } else { TRIGRAM };
    let (sql, args) = statement(table, filter);
    let mut statement = db.prepare_cached(&sql)?;
    let all = std::iter::once(expression).chain(args);
    let rows = statement.query_map(params_from_iter(all), |r| {
        let snippet: String = r.get(3)?;
        Ok(Hit {
            path: r.get(0)?,
            line: r.get(1)?,
            heading: r.get(2)?,
            snippet: snippet.split_whitespace().collect::<Vec<_>>().join(" "),
        })
    })?;
    rows.collect()
}

fn listed(db: &Connection, filter: &Filter) -> rusqlite::Result<Vec<Hit>> {
    let mut wheres = vec!["1 = 1"];
    let mut args = Vec::new();
    for (column, value) in [("f.kind", &filter.kind), ("f.status", &filter.status)] {
        if let Some(v) = value {
            wheres.push(column);
            args.push(v.clone());
        }
    }
    let mut sql = String::from(
        "SELECT s.path, min(s.line), s.heading FROM sections s JOIN files f ON f.path = s.path WHERE 1 = 1",
    );
    for column in wheres.iter().skip(1) {
        sql.push_str(&format!(" AND {column} = ?"));
    }
    if let Some(under) = &filter.under {
        sql.push_str(" AND substr(s.path, 1, length(?)) = ?");
        args.extend([under.clone(), under.clone()]);
    }
    sql.push_str(" GROUP BY s.path ORDER BY s.path");
    let mut statement = db.prepare(&sql)?;
    let rows = statement.query_map(params_from_iter(args), |r| {
        Ok(Hit {
            path: r.get(0)?,
            line: r.get(1)?,
            heading: r.get(2)?,
            snippet: String::new(),
        })
    })?;
    rows.collect()
}

pub fn find_any(db: &Connection, forms: &[String], filter: &Filter) -> rusqlite::Result<Vec<Hit>> {
    let quoted: Vec<String> = forms.iter().map(|f| format!("\"{f}\"")).collect();
    run(db, &quoted.join(" "), filter, " OR ")
}

pub fn first(
    db: &Connection,
    path: &str,
    filter: &Filter,
    mut hits: Vec<Hit>,
) -> rusqlite::Result<Vec<Hit>> {
    let own = match hits.iter().position(|h| h.path == path) {
        Some(at) => Some(hits.remove(at)),
        None => named(db, path, filter)?,
    };
    if let Some(own) = own {
        hits.insert(0, own);
        hits.truncate(LIMIT);
    }
    Ok(hits)
}

fn named(db: &Connection, path: &str, filter: &Filter) -> rusqlite::Result<Option<Hit>> {
    let under = filter.under.as_deref().unwrap_or("");
    if !path.starts_with(under) {
        return Ok(None);
    }
    let only = Filter {
        kind: filter.kind.clone(),
        status: filter.status.clone(),
        under: Some(path.to_owned()),
    };
    Ok(listed(db, &only)?.into_iter().next())
}

pub fn find(db: &Connection, words: &str, filter: &Filter) -> rusqlite::Result<Vec<Hit>> {
    if words.trim().is_empty() {
        return listed(db, filter);
    }
    let all = run(db, words, filter, " ")?;
    if all.is_empty() {
        run(db, words, filter, " OR ")
    } else {
        Ok(all)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_query_becomes_quoted_terms_and_a_quoted_phrase_stays_whole() {
        assert_eq!(
            match_expression(r#"review "the agent" AND"#, " "),
            r#""review" "the agent" "AND""#
        );
        assert_eq!(match_expression("  ", " "), "");
    }

    #[test]
    fn thai_words_use_the_trigram_index() {
        assert!(latin_only("review café"));
        assert!(!latin_only("ค้นหา"));
    }
}
