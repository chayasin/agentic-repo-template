use super::{Problem, Repo};

pub fn check(repo: &Repo) -> Vec<Problem> {
    crate::record::fallback_notice(repo.root)
        .map(|message| Problem {
            path: "repo-inbox.fallback.jsonl".into(),
            line: 0,
            check: "S-9 warn",
            message,
        })
        .into_iter()
        .collect()
}
