pub mod areas;
mod behind;
pub mod branch;
mod budget;
mod cards;
mod fence;
mod gate;
pub mod git;
pub mod header;
mod inbox;
pub mod kept;
pub mod kinds;
pub mod links;
pub mod maps;
mod merge;
pub mod moves;
pub mod owner;
pub mod profiles;
mod requirements;
mod retold;
mod roles;
pub mod stale;
mod structure;

pub use structure::{Records, Structure, Texts, report, status_head, today, warnings};

use crate::settings::Settings;
use crate::walk::Tree;
use rusqlite::Connection;
use std::collections::HashSet;
use std::path::Path;
use std::sync::OnceLock;

pub struct Problem {
    pub path: String,
    pub line: i64,
    pub check: &'static str,
    pub message: String,
}

pub struct Repo<'a> {
    pub root: &'a Path,
    pub tree: &'a Tree,
    texts: OnceLock<Texts>,
    records: OnceLock<Records>,
    pub db: &'a Connection,
    pub settings: &'a Settings,
    pub files: HashSet<&'a str>,
    pub folders: HashSet<&'a str>,
}

impl<'a> Repo<'a> {
    pub fn new(db: &'a Connection, settings: &'a Settings, tree: &'a Tree, root: &'a Path) -> Self {
        let files = tree.files.iter().map(|e| e.path.as_str()).collect();
        let folders = tree.folders.iter().map(String::as_str).collect();
        Self {
            root,
            tree,
            texts: OnceLock::new(),
            records: OnceLock::new(),
            db,
            settings,
            files,
            folders,
        }
    }
}

pub fn run(repo: &Repo, message: &str) -> rusqlite::Result<Vec<Problem>> {
    let mut problems = structure::early(repo);
    problems.extend(links::check(repo)?);
    problems.extend(structure::numbered(repo));
    problems.extend(maps::check(repo)?);
    problems.extend(kept::check(repo, message));
    problems.extend(owner::check(repo, message));
    problems.extend(gate::check(repo, message));
    problems.extend(branch::check(repo));
    problems.extend(inbox::check(repo));
    problems.extend(requirements::check(repo, message)?);
    problems.extend(roles::check(repo));
    problems.extend(areas::check(repo)?);
    problems.extend(stale::check(repo)?);
    problems.extend(structure::late(repo)?);
    problems.extend(cards::check(repo));
    problems.extend(fence::check(repo));
    problems.extend(budget::check(repo)?);
    problems.extend(behind::check(repo));
    problems.extend(merge::check(repo));
    problems.extend(profiles::check(repo));
    Ok(profiles::apply(repo, structure::excuse(repo, problems)))
}

impl Repo<'_> {
    fn texts(&self) -> &Texts {
        self.texts.get_or_init(|| Texts::load(self))
    }

    fn records(&self) -> &Records {
        self.records.get_or_init(|| Records::load(self))
    }
}
