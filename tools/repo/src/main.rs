mod branch;
mod build;
mod check;
mod code;
mod context;
mod contracts;
mod fields;
mod filing;
mod guard;
mod kinds;
mod ledger;
mod lists;
mod markdown;
mod messages;
mod queries;
mod read;
mod record;
mod search;
mod settings;
mod store;
mod tree;
mod walk;

use std::path::Path;
use std::time::Instant;

const DATABASE: &str = ".index/index-10.sqlite";

struct Session {
    db: rusqlite::Connection,
    settings: settings::Settings,
    tree: walk::Tree,
    built: build::Built,
}

struct Trace(Option<Instant>);

impl Trace {
    fn new() -> Self {
        Self(std::env::var_os("REPO_TRACE").map(|_| Instant::now()))
    }

    fn lap(&mut self, phase: &str) {
        if let Some(at) = self.0 {
            eprintln!(
                "{phase:<10} {:>6.1} ms",
                at.elapsed().as_secs_f64() * 1000.0
            );
            self.0 = Some(Instant::now());
        }
    }
}

fn refresh(root: &Path) -> Result<Session, String> {
    let mut trace = Trace::new();
    let settings = settings::Settings::read(root)?;
    std::fs::create_dir_all(root.join(".index")).map_err(|e| e.to_string())?;
    let path = root.join(DATABASE);
    let mut db = store::open(path.to_str().unwrap_or(DATABASE)).map_err(|e| e.to_string())?;
    trace.lap("open");
    let tree = walk::walk(root, &settings.skipped_folders.names);
    trace.lap("walk");
    let kinds = kinds::Kinds::new(&settings);
    let built = build::build(&mut db, root, &tree, &kinds).map_err(|e| e.to_string())?;
    trace.lap("build");
    Ok(Session {
        db,
        settings,
        tree,
        built,
    })
}

fn flag(args: &[String], name: &str) -> Option<String> {
    let at = args.iter().position(|a| a == &format!("--{name}"))?;
    args.get(at + 1).cloned()
}

fn find(session: &Session, args: &[String]) -> Result<(), String> {
    let (words, rest) = search::words_and_flags(args);
    record::check_flags(rest, &[("kind", true), ("status", true), ("under", true)])?;
    let filter = search::Filter {
        kind: flag(args, "kind"),
        status: flag(args, "status"),
        under: flag(args, "under"),
    };
    for hit in search::find(&session.db, &words, &filter).map_err(|e| e.to_string())? {
        println!(
            "{}:{}  {}  · {}",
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

fn ask(session: &Session, command: &str, args: &[String]) -> Result<bool, String> {
    let value = args.first().map_or("", String::as_str);
    let db = &session.db;
    match command {
        "related" => {
            record::check_flags(args.get(1..).unwrap_or(&[]), &[("all", false)])?;
            let all = args.iter().any(|a| a == "--all");
            let found = queries::related(db, value, all).map_err(|e| e.to_string())?;
            show(found.iter().map(queries::show))
        }
        "symbol" => {
            let found = queries::symbol(db, value).map_err(|e| e.to_string())?;
            show(found.iter().map(queries::show))
        }
        _ => show(queries::sql(db, value)?),
    }
}

fn requirements(session: &Session, command: &str, args: &[String]) -> Result<bool, String> {
    if command == "reqs" {
        record::check_flags(args, &[("state", true), ("area", true)])?;
        return show(ledger::show::list(&session.db, args)?);
    }
    let id = args.first().ok_or("usage: req RQ-<n>")?;
    show(ledger::show::story(&session.db, Path::new("."), id)?)
}

fn check(session: &Session, args: &[String]) -> Result<bool, String> {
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

fn run(command: &str, args: &[String]) -> Result<bool, String> {
    let started = Instant::now();
    let session = refresh(Path::new("."))?;
    match command {
        "index" => {
            let b = &session.built;
            println!(
                "{} files, {} changed, {} removed, {} ms",
                b.files,
                b.changed,
                b.removed,
                started.elapsed().as_millis()
            );
            Ok(true)
        }
        "find" => find(&session, args).map(|()| true),
        "related" | "symbol" | "sql" => ask(&session, command, args),
        "context" => {
            let role = args.get(1).map(String::as_str);
            context::run(&session.db, Path::new("."), args.first().map_or("", String::as_str), role)
        }
        "req" | "reqs" => requirements(&session, command, args),
        "check" => check(&session, args),
        "lists" => lists::command(&session),
        "next" => lists::next(&session, args),
        _ => Err(
            "usage: index | find \"<words>\" [--kind k] [--status s] [--under path] | related <path or ID> [--all] | context <ID> [role] | symbol <name> | sql \"<select>\" | check [--message <file>] | req RQ-<n> | reqs [--state s] [--area a] | lists | next [n]".into(),
        ),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (command, rest) = args
        .split_first()
        .map_or(("", &[][..]), |(c, r)| (c.as_str(), r));
    match command {
        "guard" => std::process::exit(guard::run(rest)),
        "contracts" => std::process::exit(contracts::run(Path::new("."))),
        _ => {}
    }
    if let Some(code) = branch::dispatch(command, rest) {
        std::process::exit(code);
    }
    if let Some(code) = record::dispatch(command, rest) {
        std::process::exit(code);
    }
    if ["move", "split", "regroup", "file-by-id"].contains(&command) {
        std::process::exit(tree::run(command, rest));
    }
    match run(command, rest) {
        Ok(true) => {}
        Ok(false) => std::process::exit(1),
        Err(message) => {
            eprintln!("{message}");
            std::process::exit(2);
        }
    }
}
