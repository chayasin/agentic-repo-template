mod adrindex;
mod adrs;
mod areas;
mod board;
mod calendar;
mod done;
mod force;
mod history;
mod lessons;
mod links;
mod milestones;
mod orphans;
mod pages;
mod pocs;
pub mod progress;
mod questions;
mod ranges;
mod ready;
mod records;
mod requests;
mod requirements;
mod roles;
mod run;
mod seen;
mod sessions;
mod standing;
mod status;
mod tasks;
mod text;

use crate::check::Repo;
use std::path::Path;

pub struct Ctx<'a> {
    pub repo: &'a Repo<'a>,
    pub root: &'a Path,
}

pub use ready::command as next;
pub use run::stale;
pub use standing::{ranked, standings};
pub use text::is_generated;
pub type Lists = Vec<(String, String)>;
type Maker = fn(&Ctx) -> rusqlite::Result<Lists>;

pub fn bare(place: &str) -> &str {
    place.trim_end_matches('/')
}

impl Ctx<'_> {
    pub fn read(&self, path: &str) -> String {
        std::fs::read_to_string(self.root.join(path)).unwrap_or_default()
    }

    pub fn has(&self, path: &str) -> bool {
        self.repo.files.contains(path)
    }

    pub fn place(&self, pick: fn(&crate::settings::Places) -> &String) -> &str {
        bare(pick(&self.repo.settings.places))
    }
}

pub struct Group {
    pub name: &'static str,
    make: Maker,
    pub watch: Vec<String>,
    pub results: bool,
}

fn record_groups(ctx: &Ctx) -> Vec<Group> {
    let places = &ctx.repo.settings.places;
    let readme = |folder: &String| ctx.has(&format!("{}/README.md", bare(folder)));
    let watch = |all: &[&String]| all.iter().map(|p| bare(p).to_owned()).collect();
    let mut found = Vec::new();
    let mut add = |name, make: Maker, watched: &[&String], results| {
        found.push(Group {
            name,
            make,
            watch: watch(watched),
            results,
        });
    };
    if readme(&places.adrs) {
        add("adrs", adrs::lists, &[&places.adrs], false);
    }
    if readme(&places.requests) {
        add("requests", requests::lists, &[&places.requests], false);
    }
    if readme(&places.questions) {
        add("questions", questions::lists, &[&places.questions], false);
    }
    if readme(&places.tasks) {
        add("milestones", milestones::lists, &[&places.tasks], true);
    }
    if requirements::wanted(ctx) {
        let rq = &places.requirements;
        add("requirements", requirements::lists, &[rq], false);
    }
    let log = format!("{}/README.md", bare(&places.sessions));
    if ctx.has(&places.status) && ctx.has(&log) {
        let all = [
            &places.sessions,
            &places.tasks,
            &places.questions,
            &places.adrs,
            &places.status,
        ];
        add("sessions", sessions::lists, &all, true);
    }
    found
}

pub fn groups(ctx: &Ctx) -> Vec<Group> {
    let mut found = record_groups(ctx);
    let areas = bare(ctx.repo.settings.places.areas_folder()).to_owned();
    if let Some(adrs) = found.iter_mut().find(|g| g.name == "adrs") {
        adrs.watch.push(areas);
    }
    found.extend(roles::group(ctx));
    found.extend(areas::group(ctx));
    found.extend(pocs::group(ctx));
    found.extend(history::group(ctx));
    found
}

impl Group {
    pub fn lists(&self, ctx: &Ctx) -> rusqlite::Result<Lists> {
        (self.make)(ctx)
    }
}

pub fn rewrite(root: &Path, under: &str) -> Result<usize, String> {
    let session = crate::refresh(root)?;
    let repo = Repo::new(&session.db, &session.settings, &session.tree, root);
    let ctx = Ctx { repo: &repo, root };
    run::write(&ctx, under, &|_| false).map_err(|e| e.to_string())
}

pub fn generated(root: &Path) -> Result<std::collections::HashSet<String>, String> {
    let session = crate::refresh(root)?;
    let repo = Repo::new(&session.db, &session.settings, &session.tree, root);
    let ctx = Ctx { repo: &repo, root };
    let mut paths = std::collections::HashSet::new();
    for group in groups(&ctx) {
        let made = group.lists(&ctx).map_err(|e| e.to_string())?;
        paths.extend(made.into_iter().map(|(path, _)| path));
    }
    Ok(paths)
}

pub fn command(session: &crate::Session) -> Result<bool, String> {
    let repo = Repo::new(
        &session.db,
        &session.settings,
        &session.tree,
        Path::new("."),
    );
    let ctx = Ctx {
        repo: &repo,
        root: Path::new("."),
    };
    let left = crate::check::branch::records_left_to_main(&repo);
    let written = run::write(&ctx, "", &left).map_err(|e| e.to_string())?;
    println!("wrote {written} lists");
    Ok(true)
}
