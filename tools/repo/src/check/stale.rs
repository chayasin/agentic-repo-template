use super::branch::records_left_to_main;
use super::{Problem, Repo};
use crate::lists::{Ctx, stale};
use std::path::Path;

pub fn check(repo: &Repo) -> rusqlite::Result<Vec<Problem>> {
    let ctx = Ctx {
        repo,
        root: Path::new("."),
    };
    let left = records_left_to_main(repo);
    Ok(stale(&ctx)?
        .into_iter()
        .filter(|path| !left(path))
        .map(|path| Problem {
            path,
            line: 0,
            check: "S-8",
            message: "the generated list is stale; run just lists".into(),
        })
        .collect())
}
