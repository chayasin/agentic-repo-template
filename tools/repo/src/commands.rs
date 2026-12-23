use crate::{Session, check, ledger, lists, queries, record, search};
use std::path::Path;

pub fn flag(args: &[String], name: &str) -> Option<String> {
    let at = args.iter().position(|a| a == &format!("--{name}"))?;
    args.get(at + 1).cloned()
}

pub fn find(session: &Session, args: &[String]) -> Result<(), String> {
    let (words, rest) = search::words_and_flags(args);
    record::check_flags(rest, &[("kind", true), ("status", true), ("under", true)])?;
    let filter = search::Filter {
        kind: flag(args, "kind"),
        status: flag(args, "status"),
        under: flag(args, "under"),
    };
    let ids = &session.ids;
    let hits = if ids.parse(words.trim()).is_some() {
        let forms = ids.forms(&session.db, words.trim())?;
        search::find_any(&session.db, &forms, &filter)
    } else {
        search::find(&session.db, &words, &filter)
    };
    let folder = lists::bare(&session.settings.places.adrs);
    let known = lists::standings(&session.db, ids, folder).map_err(|e| e.to_string())?;
    let mut hits = lists::ranked(&known, hits.map_err(|e| e.to_string())?);
    if let Some(named) = ids.stored(&session.db, words.trim())? {
        hits = search::first(&session.db, &named.path, &filter, hits).map_err(|e| e.to_string())?;
    }
    for hit in hits {
        let mark = known.get(&hit.path);
        let mark = mark.map_or_else(String::new, |s| format!("[{}]  ", s.mark));
        println!(
            "{}:{}  {mark}{}  · {}",
            hit.path, hit.line, hit.heading, hit.snippet
        );
    }
    Ok(())
}

fn show(lines: impl IntoIterator<Item = String>) -> Result<bool, String> {
    for line in lines {
        println!("{line}");
    }
    Ok(true)
}

pub fn ask(session: &Session, command: &str, args: &[String]) -> Result<bool, String> {
    let value = args.first().map_or("", String::as_str);
    let db = &session.db;
    match command {
        "related" => {
            record::check_flags(args.get(1..).unwrap_or(&[]), &[("all", false)])?;
            let all = args.iter().any(|a| a == "--all");
            let found =
                queries::related(db, &session.ids, value, all).map_err(|e| e.to_string())?;
            show(found.iter().map(queries::show))
        }
        "symbol" => {
            let found = queries::symbol(db, value).map_err(|e| e.to_string())?;
            show(found.iter().map(queries::show))
        }
        _ => {
            record::check_flags(args.get(1..).unwrap_or(&[]), &[("json", false)])?;
            let json = args.iter().skip(1).any(|a| a == "--json");
            show(queries::sql(db, value, json)?)
        }
    }
}

pub fn requirements(session: &Session, command: &str, args: &[String]) -> Result<bool, String> {
    if command == "reqs" {
        record::check_flags(args, &[("state", true), ("area", true)])?;
        return show(ledger::show::list(&session.db, args)?);
    }
    let want = args.first().ok_or("usage: req req-<n>")?;
    let found = session.ids.stored(&session.db, want)?;
    let id = found.map_or_else(|| want.clone(), |r| r.id);
    show(ledger::show::story(&session.db, Path::new("."), &id)?)
}

pub fn check(session: &Session, args: &[String]) -> Result<bool, String> {
    record::check_flags(args, &[("message", true)])?;
    let message = match flag(args, "message") {
        Some(file) => std::fs::read_to_string(&file).map_err(|e| format!("{file}: {e}"))?,
        None => String::new(),
    };
    let root = Path::new(".");
    let repo = check::Repo::new(&session.db, &session.settings, &session.tree, root);
    let problems = check::run(&repo, &message).map_err(|e| e.to_string())?;
    Ok(check::report(&repo, &problems))
}
