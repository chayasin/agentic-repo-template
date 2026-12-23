use super::Ctx;
use crate::filing::adr;

const ROWS: &str = "SELECT a.name, (SELECT group_concat(f.path, char(31)) FROM files f
  JOIN fields x ON x.path = f.path AND x.key = 'area' AND x.idx = -1
  JOIN area_names n ON n.name = x.value AND n.area = a.name
  JOIN fields s ON s.path = f.path AND s.key = 'status' AND s.idx = -1
  WHERE f.kind = 'adr' AND s.value = 'accepted')
  FROM areas a WHERE a.status <> 'retired' ORDER BY a.name";

const HEAD: &str = "## In force by area\n\nAn accepted ADR with no `area` holds in every area; these hold in one.\n\n| Area | In force |\n|---|---|";

fn link(folder: &str, path: &str) -> String {
    let rel = path.strip_prefix(&format!("{folder}/")).unwrap_or(path);
    let id = adr::id_at(rel).unwrap_or_else(|| rel.to_owned());
    format!("[{id}]({rel})")
}

fn cell(folder: &str, paths: Option<String>) -> String {
    let mut all: Vec<String> = paths
        .unwrap_or_default()
        .split('\u{1f}')
        .filter(|p| !p.is_empty())
        .map(str::to_owned)
        .collect();
    all.sort();
    let links: Vec<String> = all.iter().map(|p| link(folder, p)).collect();
    if links.is_empty() {
        "—".to_owned()
    } else {
        links.join(", ")
    }
}

pub fn section(ctx: &Ctx, folder: &str) -> Option<String> {
    let mut statement = ctx.repo.db.prepare(ROWS).ok()?;
    let rows: Vec<(String, Option<String>)> = statement
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .ok()?
        .flatten()
        .collect();
    if rows.is_empty() {
        return None;
    }
    let lines: Vec<String> = rows
        .into_iter()
        .map(|(area, paths)| format!("| {area} | {} |", cell(folder, paths)))
        .collect();
    Some(format!("{HEAD}\n{}", lines.join("\n")))
}
