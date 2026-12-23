use super::formats::frozen_paths;
use super::header;
use super::shared::problem;
use crate::check::{Problem, Repo};
use std::collections::HashMap;

#[derive(Default, PartialEq, Debug)]
pub struct Head {
    pub historical: bool,
    pub date: Option<String>,
    pub reviewed: Option<String>,
}

fn dated(part: &str) -> Option<String> {
    let day = part.get(..10)?;
    let shaped = day.bytes().enumerate().all(|(i, b)| {
        if i == 4 || i == 7 {
            b == b'-'
        } else {
            b.is_ascii_digit()
        }
    });
    let ends = part[10..]
        .chars()
        .next()
        .is_none_or(|c| !c.is_alphanumeric());
    (shaped && ends).then(|| day.to_owned())
}

pub fn head(text: &str) -> Option<Head> {
    let body = header::read(text).body;
    let top = body.split('\n').take(8).collect::<Vec<_>>().join("\n");
    let start = top.find("Status: ")? + "Status: ".len();
    let line = top[start..].split('*').next()?;
    let mut found = Head::default();
    for part in line.split(", ").skip(1) {
        match part {
            "historical" => found.historical = true,
            "living" => {}
            p if p.starts_with("version ") => {}
            p if found.date.is_none() => {
                found.date = dated(p);
                if found.date.is_none() {
                    break;
                }
            }
            p => {
                found.reviewed = p.strip_prefix("reviewed ").and_then(dated);
                break;
            }
        }
    }
    Some(found)
}

fn faults(path: &str, h: &Head, frozen: &HashMap<String, String>) -> Vec<String> {
    let mut found = Vec::new();
    match (h.historical, frozen.get(path)) {
        (true, None) => found.push("historical, but no chapter freezes it".to_owned()),
        (false, Some(by)) => found.push(format!(
            "{by} freezes it, but its status line is not historical"
        )),
        _ => {}
    }
    if let (Some(date), Some(seen)) = (&h.date, &h.reviewed)
        && seen < date
    {
        found.push(format!("reviewed {seen} is before its date {date}"));
    }
    found
}

pub fn check(repo: &Repo) -> Vec<Problem> {
    let frozen = frozen_paths(repo);
    let mut problems = Vec::new();
    for (path, text) in repo.texts().iter() {
        let Some(h) = head(text) else {
            continue;
        };
        for m in faults(path, &h, &frozen) {
            problems.push(problem(path, 0, "S-5", m));
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_head_reads_life_date_and_reviewed_and_stops_at_the_rest() {
        let h = head(
            "# T\n\n*Status: accepted, historical, 2026-12-18, reviewed 2027-03-02, task D-60.*\n",
        );
        assert_eq!(
            h,
            Some(Head {
                historical: true,
                date: Some("2026-12-18".into()),
                reviewed: Some("2027-03-02".into()),
            })
        );
        let plain =
            head("# T\n\n*Status: draft, version 0.1, 2026-12-18. Reviewed by all, 2027.*\n");
        assert_eq!(
            plain.map(|h| (h.historical, h.reviewed)),
            Some((false, None))
        );
        let early = head("# T\n*Status: draft, 2026-12-18, reviewed 2026-12-01.*\n").expect("head");
        assert_eq!(faults("d.md", &early, &HashMap::new()).len(), 1);
    }
}
