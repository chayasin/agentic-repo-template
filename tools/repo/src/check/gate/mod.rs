mod approval;
mod fields;
mod plain;
mod relaxed;
mod rules;
mod tier;

pub use approval::approved;
pub use relaxed::{Excuse, exceptions, profiles_on_main, warn_only};

use super::{Problem, Repo};

type Hit = (String, String);

pub fn check(repo: &Repo, message: &str) -> Vec<Problem> {
    if message.is_empty() {
        return Vec::new();
    }
    let judged = rules::judged(repo);
    let paths = super::owner::taken(message);
    let mut hits = rules::Gated::of(&judged).hits(&paths);
    hits.extend(fields::hits(&rules::Gated::of(&judged), &paths));
    hits.extend(tier::hits(repo));
    if hits.is_empty() {
        return Vec::new();
    }
    let Err(why) = approved(repo, message) else {
        return Vec::new();
    };
    hits.into_iter()
        .map(|(path, what)| Problem {
            path,
            line: 0,
            check: "S-26",
            message: format!("{what}; {why}"),
        })
        .collect()
}
