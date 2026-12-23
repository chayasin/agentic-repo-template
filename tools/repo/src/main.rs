mod adapt;
mod branch;
mod build;
mod cache;
mod check;
mod code;
mod commands;
mod context;
mod contracts;
mod fields;
mod filing;
mod guard;
mod ids;
mod kinds;
mod ledger;
mod lists;
mod markdown;
mod messages;
mod pocs;
mod queries;
mod read;
mod record;
mod roles;
mod search;
mod settings;
mod stale;
mod store;
mod tree;
mod views;
mod walk;
mod workkinds;

use std::path::Path;
use std::time::Instant;

const DATABASE: &str = ".index/index-11.sqlite";

struct Session {
    db: rusqlite::Connection,
    settings: settings::Settings,
    ids: ids::Ids,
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
    let ids = ids::Ids::new(&settings, root);
    let built = build::build(&mut db, root, &tree, (&kinds, &ids)).map_err(|e| e.to_string())?;
    trace.lap("build");
    adapt::refresh(&db, root, &settings.branches.main).map_err(|e| e.to_string())?;
    trace.lap("items");
    Ok(Session {
        db,
        settings,
        ids,
        tree,
        built,
    })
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
        "find" => commands::find(&session, args).map(|()| true),
        "related" | "symbol" | "sql" => commands::ask(&session, command, args),
        "context" => {
            let role = args.get(1).map(String::as_str);
            context::run(&session, Path::new("."), args.first().map_or("", String::as_str), role)
        }
        "req" | "reqs" => commands::requirements(&session, command, args),
        "check" => commands::check(&session, args),
        "lists" => lists::command(&session),
        "stale" => stale::command(&session),
        "next" => lists::next(&session, args),
        "progress" => lists::progress::command(&session, args),
        _ => Err(
            "usage: index | find \"<words>\" [--kind k] [--status s] [--under path] | related <path or ID> [--all] | context <ID> [role] | symbol <name> | sql \"<select>\" | check [--message <file>] | req req-<n> | reqs [--state s] [--area a] | lists | stale | next [n] | progress [milestone or task ID] [--json]".into(),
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
        "cached" => std::process::exit(cache::run(rest)),
        _ => {}
    }
    if let Some(code) = branch::dispatch(command, rest) {
        std::process::exit(code);
    }
    if let Some(code) = record::dispatch(command, rest) {
        std::process::exit(code);
    }
    if ["move", "split", "regroup", "move-to-dates"].contains(&command) {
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
