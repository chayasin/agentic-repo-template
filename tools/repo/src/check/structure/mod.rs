mod adrplace;
mod adrs;
mod arrows;
mod comments;
mod config;
mod crates;
mod docs;
mod entries;
mod filed;
mod flow;
mod formats;
mod hash;
mod header;
mod kindfiles;
mod life;
mod lines;
mod questions;
mod records;
mod refs;
mod sessions;
mod shared;
mod tasks;
mod texts;
mod tree;
mod words;

use super::{Problem, Repo};
use std::time::{SystemTime, UNIX_EPOCH};

pub use config::Structure;
pub use crates::tables as dependency_tables;
pub use filed::folder_date;
pub use life::head as status_head;
pub use records::Records;
pub use texts::Texts;

pub fn early(repo: &Repo) -> Vec<Problem> {
    let mut problems = tree::placed(repo);
    problems.extend(tree::readme_only(repo));
    problems.extend(tree::names(repo));
    problems.extend(filed::filed(repo));
    problems.extend(entries::check(repo));
    problems.extend(flow::check(repo));
    problems.extend(docs::lengths(repo));
    problems.extend(docs::status_lines(repo));
    problems.extend(life::check(repo));
    problems.extend(adrs::headers(repo));
    problems.extend(questions::headers(repo));
    problems.extend(tasks::headers(repo));
    problems.extend(kindfiles::check(repo));
    problems.extend(formats::check(repo));
    problems.extend(sessions::headers(repo));
    problems.extend(sessions::now_length(repo));
    problems
}

pub fn numbered(repo: &Repo) -> Vec<Problem> {
    refs::numbered(repo)
}

pub fn late(repo: &Repo) -> rusqlite::Result<Vec<Problem>> {
    let mut problems = refs::superseded_links(repo);
    problems.extend(arrows::check(repo)?);
    problems.extend(crates::check(repo));
    problems.extend(words::check(repo));
    problems.extend(comments::check(repo));
    problems.extend(lines::check(repo));
    Ok(problems)
}

fn civil(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(month <= 2), month, day)
}

pub fn today() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let (y, m, d) = civil(i64::try_from(secs / 86_400).unwrap_or(0));
    format!("{y:04}-{m:02}-{d:02}")
}

fn excused(list: &[super::gate::Excuse], problem: &Problem, today: &str) -> bool {
    list.iter().any(|e| {
        problem.check.starts_with(e.check.as_str())
            && problem.path == e.path
            && e.until.as_str() >= today
    })
}

pub fn excuse(repo: &Repo, problems: Vec<Problem>) -> Vec<Problem> {
    let today = today();
    let list = super::gate::exceptions(repo);
    problems
        .into_iter()
        .filter(|p| !excused(&list, p, &today))
        .collect()
}

fn is_warning(warn_only: &[String], problem: &Problem) -> bool {
    problem.check.ends_with("warn") || warn_only.iter().any(|c| c == problem.check)
}

pub fn warnings(repo: &Repo, problems: &[Problem]) -> Vec<(String, usize)> {
    let mut found: Vec<(String, usize)> = Vec::new();
    let warn_only = super::gate::warn_only(repo);
    for p in problems.iter().filter(|p| is_warning(&warn_only, p)) {
        let rule = p.check.split(' ').next().unwrap_or(p.check);
        match found.iter_mut().find(|(r, _)| r == rule) {
            Some(seen) => seen.1 += 1,
            None => found.push((rule.to_owned(), 1)),
        }
    }
    found
}

pub fn report(repo: &Repo, problems: &[Problem]) -> bool {
    for p in problems {
        let line = if p.line > 0 {
            format!(":{}", p.line)
        } else {
            String::new()
        };
        println!("{}{line}  {}  {}", p.path, p.check, p.message);
    }
    let warn_only = super::gate::warn_only(repo);
    let warnings = problems
        .iter()
        .filter(|p| is_warning(&warn_only, p))
        .count();
    let failures = problems.len() - warnings;
    println!("structure: {failures} failures, {warnings} warnings");
    failures == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_since_the_epoch_give_the_calendar_date() {
        assert_eq!(civil(0), (1970, 1, 1));
        assert_eq!(civil(20_453), (2025, 12, 31));
        assert_eq!(civil(20_487), (2026, 2, 3));
        assert_eq!(civil(19_782), (2024, 2, 29));
    }
}
