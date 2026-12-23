use super::{Problem, Repo};
use std::collections::{HashMap, HashSet};

fn needs_map(repo: &Repo, folder: &str) -> bool {
    let exempt = &repo.settings.map_exempt;
    let slash = format!("{folder}/");
    if repo.settings.is_owner(&slash) || exempt.folders.iter().any(|f| f == folder) {
        return false;
    }
    if exempt.under.iter().any(|u| slash.starts_with(u.as_str())) {
        return false;
    }
    !folder.split('/').any(|part| part == "src")
}

fn parent(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(p, _)| p)
}

fn mapped(repo: &Repo) -> rusqlite::Result<HashMap<String, HashSet<String>>> {
    let mut statement = repo.db.prepare("SELECT path, target FROM links WHERE path LIKE '%README.md' OR path IN (SELECT target FROM links WHERE path LIKE '%README.md')")?;
    let rows = statement.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
    let hops: HashSet<&str> = repo
        .settings
        .map_hop
        .folders
        .iter()
        .map(|f| f.trim_end_matches('/'))
        .collect();
    let mut map: HashMap<String, HashSet<String>> = HashMap::new();
    for row in rows {
        let (from, target) = row?;
        let folder = parent(&from);
        let is_readme = from.ends_with("/README.md");
        if is_readme || hops.contains(folder) {
            map.entry(folder.to_string())
                .or_default()
                .insert(child(folder, &target));
        }
    }
    Ok(map)
}

fn child(folder: &str, target: &str) -> String {
    let inside = target
        .strip_prefix(folder)
        .and_then(|rest| rest.strip_prefix('/'));
    match inside.and_then(|rest| rest.split('/').next()) {
        Some(first) => format!("{folder}/{first}"),
        None => target.to_string(),
    }
}

fn linked(names: Option<&HashSet<String>>, entry: &str) -> bool {
    names.is_some_and(|n| n.contains(entry))
}

pub fn check(repo: &Repo) -> rusqlite::Result<Vec<Problem>> {
    let map = mapped(repo)?;
    let mut entries: Vec<&str> = repo
        .files
        .iter()
        .chain(repo.folders.iter())
        .copied()
        .filter(|p| p.contains('/') && !p.ends_with("/README.md") && *p != "README.md")
        .collect();
    entries.sort_unstable();
    let mut problems = Vec::new();
    for entry in entries {
        let folder = parent(entry);
        if !needs_map(repo, folder)
            || repo.settings.is_owner(entry)
            || linked(map.get(folder), entry)
        {
            continue;
        }
        problems.push(Problem {
            path: entry.into(),
            line: 0,
            check: "S-8 warn",
            message: format!("not in {folder}/README.md"),
        });
    }
    Ok(problems)
}
