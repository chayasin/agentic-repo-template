use super::answers;
use super::flush::{self, Line};
use super::inbox;
use super::text;
use crate::branch::Ctx;
use crate::branch::lock::Lock;
use crate::lists::bare;

fn prompt_of(raw: &str) -> Option<Option<String>> {
    let (value, words) = answers::from_hook(raw)?;
    if let Some(prompt) = value.get("prompt").and_then(|p| p.as_str()) {
        return Some(Some(prompt.to_owned()));
    }
    value.get("tool_input")?;
    Some(words)
}

pub(super) fn line_of(raw: &str, number: usize, now: &str) -> Option<Option<Line>> {
    let prompt = prompt_of(raw)?;
    let at = serde_json::from_str::<serde_json::Value>(raw)
        .ok()
        .and_then(|v| v.get("at").and_then(|a| a.as_str().map(str::to_owned)))
        .filter(|a| a.len() >= 16 && a.is_char_boundary(16))
        .unwrap_or_else(|| now.to_owned());
    let Some(prompt) = prompt.filter(|p| !p.trim().is_empty() && !inbox::machine_made(p)) else {
        return Some(None);
    };
    Some(Some(Line {
        name: format!("fallback-{number:08}"),
        at,
        prompt,
        by: "hook",
    }))
}

fn file_lines(ctx: &Ctx, lines: &mut [Line]) -> Result<(), String> {
    flush::checked(ctx)?;
    lines.sort_by(|a, b| (&a.at, &a.name).cmp(&(&b.at, &b.name)));
    let filed = flush::apply(ctx, lines).and_then(|done| flush::commit(ctx, &done.ids));
    if let Err(why) = filed {
        flush::revert(ctx, bare(&ctx.settings.places.requests));
        return Err(format!("{why}; the fallback inbox is kept"));
    }
    Ok(())
}

fn put_back(path: &std::path::Path, text: &str) {
    if !text.is_empty() {
        let _ = inbox::append(path, text);
    }
}

fn sorted(raw: &str, now: &str) -> (Vec<Line>, Vec<String>) {
    let (mut lines, mut kept) = (Vec::new(), Vec::new());
    for (number, raw_line) in raw.lines().filter(|l| !l.trim().is_empty()).enumerate() {
        match line_of(raw_line, number, now) {
            Some(Some(line)) => lines.push(line),
            Some(None) => {}
            None => kept.push(format!("{raw_line}\n")),
        }
    }
    (lines, kept)
}

fn mtime_stamp(path: &std::path::Path) -> String {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or_else(text::now_utc, |d| text::stamp_of(d.as_secs()))
}

pub(super) fn leftovers(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    let prefix = format!("{}.filing-", inbox::FALLBACK);
    let mut found: Vec<std::path::PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with(&prefix))
        })
        .collect();
    found.sort();
    found
}

fn with_newline(text: &str) -> String {
    if text.is_empty() || text.ends_with('\n') {
        text.to_owned()
    } else {
        format!("{text}\n")
    }
}

pub(super) fn read_all(files: &[std::path::PathBuf]) -> String {
    files
        .iter()
        .map(|f| with_newline(&std::fs::read_to_string(f).unwrap_or_default()))
        .collect()
}

fn open_ctx(dir: &std::path::Path) -> Result<Ctx, String> {
    let home = dir
        .to_string_lossy()
        .strip_suffix("/.git")
        .map(std::path::PathBuf::from);
    Ctx::open(&home.ok_or("not a normal checkout")?)
}

fn fresh_name(dir: &std::path::Path, pid: u32) -> std::path::PathBuf {
    let nanos = std::time::UNIX_EPOCH.elapsed().map_or(0, |d| d.as_nanos());
    for n in 0.. {
        let name = format!("{}.filing-{pid}-{nanos}-{n}", inbox::FALLBACK);
        let path = dir.join(name);
        if !path.exists() {
            return path;
        }
    }
    unreachable!()
}

pub fn run(cwd: &std::path::Path) -> Result<usize, String> {
    let Some(dir) = inbox::common_dir(cwd) else {
        return Ok(0);
    };
    let path = dir.join(inbox::FALLBACK);
    if !path.exists() && leftovers(&dir).is_empty() {
        return Ok(0);
    }
    let ctx = open_ctx(&dir)?;
    let _lock = Lock::acquire(&ctx.root)?;
    let others = leftovers(&dir);
    let work = fresh_name(&dir, std::process::id());
    let _ = std::fs::rename(&path, &work);
    let first = std::fs::read_to_string(&work).unwrap_or_default();
    let mut files = others.clone();
    files.push(work.clone());
    let raw = format!("{}{}", read_all(&others), with_newline(&first));
    let (mut lines, kept) = sorted(&raw, &mtime_stamp(&work));
    let filed = if lines.is_empty() {
        Ok(())
    } else {
        file_lines(&ctx, lines.as_mut_slice())
    };
    let back = match &filed {
        Ok(()) => kept.concat(),
        Err(_) => raw.clone(),
    };
    put_back(&path, &back);
    let late = std::fs::read_to_string(&work).unwrap_or_default();
    if let Some(tail) = late.get(first.len()..) {
        put_back(&path, &with_newline(tail));
    }
    files.iter().for_each(|f| {
        let _ = std::fs::remove_file(f);
    });
    filed.map(|()| lines.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_private_name_never_lands_on_an_existing_file() {
        let dir = tempfile::tempdir().expect("dir");
        let mut seen = std::collections::HashSet::new();
        for _ in 0..50 {
            let name = fresh_name(dir.path(), 7);
            assert!(!name.exists());
            std::fs::write(&name, "x").expect("write");
            assert!(seen.insert(name));
        }
    }
}
