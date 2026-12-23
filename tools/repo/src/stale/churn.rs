use super::{Line, read};
use crate::Session;
use crate::check::status_head;
use std::collections::BTreeSet;
use std::path::Path;
use std::process::{Command, Stdio};

const DOC_AREA: &str = "SELECT d.path, p.prefix FROM area_docs d JOIN area_paths p ON p.area = d.area AND p.excluded = 0
  UNION SELECT g.path, p.prefix FROM folder_agents g JOIN area_paths p ON p.area = g.area AND p.excluded = 0
  ORDER BY 1";

fn lands_since(root: &Path, main: &str, day: &str, paths: &[String]) -> usize {
    let since = format!("--since={day}T23:59:59");
    let mut args = vec![
        "rev-list",
        "--count",
        "--first-parent",
        since.as_str(),
        main,
        "--",
    ];
    args.extend(paths.iter().map(String::as_str));
    let out = Command::new("git")
        .args(&args)
        .current_dir(root)
        .stderr(Stdio::null())
        .output();
    let text = out.ok().filter(|o| o.status.success());
    text.and_then(|o| String::from_utf8_lossy(&o.stdout).trim().parse().ok())
        .unwrap_or(0)
}

pub fn lines(session: &Session, root: &Path, docs: &BTreeSet<String>) -> Vec<Line> {
    let Some(limit) = session.settings.years.adapt.stale_after_lands else {
        return Vec::new();
    };
    let mut by_doc: Vec<(String, Vec<String>)> = Vec::new();
    for (doc, prefix) in super::rows(session, DOC_AREA) {
        match by_doc.last_mut() {
            Some((d, paths)) if *d == doc => paths.push(prefix),
            _ => by_doc.push((doc, vec![prefix])),
        }
    }
    let main = &session.settings.branches.main;
    let mut found = Vec::new();
    for (doc, paths) in by_doc.into_iter().filter(|(d, _)| docs.contains(d)) {
        let Some(head) = status_head(&read(root, &doc)) else {
            continue;
        };
        let Some(day) = head.reviewed.or(head.date) else {
            continue;
        };
        let count = lands_since(root, main, &day, &paths);
        if count > limit {
            let name = format!("{count} lands on its area since {day}, over {limit}");
            found.push(Line {
                path: doc,
                line: 0,
                reason: "lands since review",
                name,
            });
        }
    }
    found
}
