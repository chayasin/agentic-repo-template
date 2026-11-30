use crate::branch::Ctx;

fn row(name: &str) -> String {
    format!(
        "| [{name}/]({name}/README.md) | What the owner wants built, one file per requirement, with its history |"
    )
}

pub fn parent_readme(folder: &str) -> Option<String> {
    let (parent, _) = folder.trim_end_matches('/').rsplit_once('/')?;
    Some(format!("{parent}/README.md"))
}

pub fn ensure(ctx: &Ctx, folder: &str) -> Result<(), String> {
    let Some(path) = parent_readme(folder) else {
        return Ok(());
    };
    let Ok(text) = std::fs::read_to_string(ctx.root.join(&path)) else {
        return Ok(());
    };
    let name = folder
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or("");
    if text.contains(&format!("]({name}/README.md)")) {
        return Ok(());
    }
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let at = lines
        .iter()
        .rposition(|l| l.starts_with("| ["))
        .map_or(lines.len(), |i| i + 1);
    lines.insert(at, row(name));
    std::fs::write(ctx.root.join(&path), lines.join("\n") + "\n")
        .map_err(|e| format!("{path}: {e}"))
}
