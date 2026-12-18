use super::{hook, inbox};
use crate::branch::Ctx;
use crate::lists::bare;
use crate::messages;
use std::path::Path;

fn names(dir: &Path) -> Vec<String> {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect()
}

fn order(file: &Path) -> (String, u64) {
    let name = file
        .file_name()
        .map_or(String::new(), |n| n.to_string_lossy().into_owned());
    let session = name
        .get(11..)
        .and_then(|rest| rest.split('-').next())
        .and_then(|n| n.parse().ok())
        .unwrap_or(0);
    (name.chars().take(10).collect(), session)
}

fn filed(ctx: &Ctx, want: usize) -> Vec<String> {
    let root = ctx.root.join(bare(&ctx.settings.places.requests));
    let mut files = Vec::new();
    for year in names(&root) {
        for month in names(&root.join(&year)) {
            let folder = root.join(&year).join(&month);
            files.extend(names(&folder).into_iter().map(|f| folder.join(f)));
        }
    }
    files.retain(|f| f.extension().is_some_and(|e| e == "md"));
    files.sort_by_key(|f| order(f));
    let mut found = Vec::new();
    for file in files.iter().rev() {
        let body = std::fs::read_to_string(file).unwrap_or_default();
        for heading in messages::headings(&body).iter().rev() {
            found.extend(messages::words(&body, &heading.id));
        }
        if found.len() >= want {
            break;
        }
    }
    found.truncate(want);
    found
}

fn waiting(dir: &Path) -> Vec<String> {
    inbox::waiting(dir)
        .iter()
        .filter_map(|f| std::fs::read_to_string(f).ok())
        .filter_map(|raw| hook::strings(&raw))
        .filter_map(|fields| fields.into_iter().find(|(k, _)| k == "prompt"))
        .map(|(_, words)| words.trim().to_owned())
        .collect()
}

pub fn refuse(ctx: &Ctx, dir: &Path, words: &str) -> Result<(), String> {
    let window = ctx.settings.requests.repeat_window;
    let recent: Vec<String> = waiting(dir)
        .into_iter()
        .rev()
        .chain(filed(ctx, window))
        .take(window)
        .collect();
    if recent.iter().any(|r| r == words.trim()) {
        return Err(format!(
            "these words are one of the last {window} messages already; nothing was recorded (the hook records each prompt, so a message said mid-turn may be filed already: just find it; if the owner did say it again, record it with just request --again)"
        ));
    }
    Ok(())
}
