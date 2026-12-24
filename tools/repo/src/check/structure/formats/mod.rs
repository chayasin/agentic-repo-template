mod areas;
mod chapters;
mod front;
mod headers;
mod lessons;
mod origins;
mod requests;
mod roles;
mod tasks;

use crate::check::{Problem, Repo};
use crate::contracts::Judge;

pub use chapters::frozen_paths;

const SCHEMAS: [&str; 6] = [
    "repo-chapter",
    "repo-role",
    "repo-kind",
    "repo-area",
    "repo-poc",
    "repo-lesson",
];

pub fn check(repo: &Repo) -> Vec<Problem> {
    let judge = Judge::load(repo.root, &SCHEMAS);
    let mut problems = headers::check(repo, &judge);
    problems.extend(roles::check(repo));
    problems.extend(areas::check(repo));
    problems.extend(lessons::check(repo, &judge));
    problems.extend(tasks::check(repo));
    problems.extend(requests::check(repo));
    problems.extend(chapters::check(repo, &judge));
    problems
}
