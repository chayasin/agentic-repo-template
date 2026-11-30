use std::path::Path;

const TABLE: &str = "docs/conventions/context.md";
const FOLDER: &str = "docs/conventions";

pub fn resolve(folder: &str, target: &str) -> String {
    let mut parts: Vec<&str> = folder.split('/').filter(|p| !p.is_empty()).collect();
    for step in target.split('/') {
        match step {
            ".." => {
                parts.pop();
            }
            "." | "" => {}
            other => parts.push(other),
        }
    }
    parts.join("/")
}

fn bold(cell: &str) -> String {
    let inner = cell.trim_start_matches("**");
    inner.split("**").next().unwrap_or("").trim().to_lowercase()
}

pub fn list(root: &Path, name: &str) -> Result<Vec<String>, String> {
    let text = std::fs::read_to_string(root.join(TABLE)).map_err(|e| format!("{TABLE}: {e}"))?;
    let want = super::alias::role(name);
    for line in text.lines().filter(|l| l.starts_with('|')) {
        let cells: Vec<&str> = line.split('|').skip(1).map(str::trim).collect();
        if cells.len() < 3 || bold(cells[0]) != want {
            continue;
        }
        let first = super::links(cells[1], FOLDER);
        let later = super::links(cells[2], FOLDER);
        let mut out: Vec<String> = first
            .into_iter()
            .map(|p| format!("read      {p}"))
            .collect();
        out.extend(later.into_iter().map(|p| format!("if needed {p}")));
        return Ok(out);
    }
    Err(format!("{name}: no such role in {TABLE}"))
}
