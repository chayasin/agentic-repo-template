use super::{Problem, Repo};
use std::collections::HashMap;

const OPEN: &str = "SELECT t.path, a.path,
  (SELECT group_concat(g.path, char(31)) FROM folder_agents g WHERE g.area = n.area)
  FROM tasks t JOIN task_states s ON s.name = t.state
  LEFT JOIN area_names n ON n.name = t.area
  LEFT JOIN areas a ON a.name = n.area
  WHERE s.core NOT IN ('done', 'dropped')
  ORDER BY t.path";

struct Load {
    parts: Vec<(String, u64)>,
}

impl Load {
    fn total(&self) -> u64 {
        self.parts.iter().map(|(_, n)| n).sum()
    }

    fn said(&self, budget: u64) -> String {
        let parts: Vec<String> = self.parts.iter().map(|(p, n)| format!("{p} {n}")).collect();
        format!(
            "{} bytes always loaded ({}), over context.budgetBytes {budget}",
            self.total(),
            parts.join(", ")
        )
    }
}

fn sizes<'a>(repo: &'a Repo<'a>) -> HashMap<&'a str, u64> {
    let files = repo.tree.files.iter();
    files
        .map(|e| (e.path.as_str(), u64::try_from(e.size).unwrap_or(0)))
        .collect()
}

fn base(repo: &Repo, size: &HashMap<&str, u64>) -> Load {
    let fixed = [
        "AGENTS.md",
        "CLAUDE.md",
        repo.settings.places.status.as_str(),
    ];
    let mut parts: Vec<(String, u64)> = fixed
        .iter()
        .filter_map(|p| Some(((*p).to_owned(), *size.get(p)?)))
        .collect();
    let roles = format!(
        "{}/",
        repo.settings.places.roles_folder().trim_end_matches('/')
    );
    let largest = size
        .iter()
        .filter(|(p, _)| {
            p.strip_prefix(roles.as_str())
                .is_some_and(|n| n.ends_with(".md") && n != "README.md" && !n.contains('/'))
        })
        .max_by_key(|(p, n)| (**n, std::cmp::Reverse(**p)));
    parts.extend(largest.map(|(p, n)| ((*p).to_owned(), *n)));
    Load { parts }
}

type Row = (String, Option<String>, Option<String>);

fn open_tasks(repo: &Repo) -> rusqlite::Result<Vec<Row>> {
    let mut statement = repo.db.prepare(OPEN)?;
    let rows = statement.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
    rows.collect()
}

fn with_task(base: &Load, row: &Row, size: &HashMap<&str, u64>) -> Load {
    let (task, area, agents) = row;
    let mut paths = vec![task.clone()];
    paths.extend(area.clone());
    paths.extend(
        agents
            .iter()
            .flat_map(|a| a.split('\u{1f}').map(str::to_owned)),
    );
    let mut parts = base.parts.clone();
    parts.extend(paths.into_iter().filter_map(|p| {
        let n = *size.get(p.as_str())?;
        Some((p, n))
    }));
    Load { parts }
}

pub fn check(repo: &Repo) -> rusqlite::Result<Vec<Problem>> {
    let Some(context) = &repo.settings.years.context else {
        return Ok(Vec::new());
    };
    let budget = context.budget_bytes;
    let size = sizes(repo);
    let base = base(repo, &size);
    let over = |path: &str, load: &Load| Problem {
        path: path.into(),
        line: 0,
        check: "S-28",
        message: load.said(budget),
    };
    if base.total() > budget {
        return Ok(vec![over("AGENTS.md", &base)]);
    }
    let mut found = Vec::new();
    for row in open_tasks(repo)? {
        let load = with_task(&base, &row, &size);
        if load.total() > budget {
            found.push(over(&row.0, &load));
        }
    }
    Ok(found)
}
