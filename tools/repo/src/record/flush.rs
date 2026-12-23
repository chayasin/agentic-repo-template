use super::hook;
use super::inbox;
use super::request::{self, Target};
use crate::branch::lock::Lock;
use crate::branch::{Ctx, git};
use crate::lists::bare;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub struct Flushed {
    pub ids: Vec<String>,
    pub last_path: String,
}

pub struct Line {
    pub name: String,
    pub at: String,
    pub prompt: String,
    pub by: &'static str,
}

fn parse(raw: &str, name: &str) -> Result<Line, String> {
    let fields = hook::strings(raw).ok_or_else(|| format!("an inbox line is not JSON: {raw}"))?;
    let get = |key: &str| {
        fields
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.clone())
    };
    let at = get("at").filter(|a| a.len() >= 16 && a.is_char_boundary(16));
    Ok(Line {
        name: name.to_owned(),
        at: at.ok_or_else(|| format!("an inbox line has no time: {raw}"))?,
        prompt: get("prompt").ok_or_else(|| format!("an inbox line has no prompt: {raw}"))?,
        by: if get("by").as_deref() == Some("hook") {
            "hook"
        } else {
            "hand"
        },
    })
}

pub(super) fn apply(ctx: &Ctx, lines: &[Line]) -> Result<Flushed, String> {
    let folder = bare(&ctx.settings.places.requests).to_owned();
    let mut files: BTreeMap<String, Target> = BTreeMap::new();
    let (mut ids, mut last_path) = (Vec::new(), String::new());
    for line in lines {
        let date = &line.at[..10];
        let (id, path) = request::place(ctx, &mut files, &folder, date)?;
        let target = files.get_mut(&path).ok_or("no target")?;
        target.push(&id, line);
        ids.push(id);
        last_path = path;
    }
    request::write_all(ctx, &files)?;
    Ok(Flushed { ids, last_path })
}

pub(super) fn revert(ctx: &Ctx, folder: &str) {
    for head in [
        ["reset", "-q", "--"],
        ["checkout", "-q", "--"],
        ["clean", "-fdq", "--"],
    ] {
        let _ = git::run(&ctx.root, &[head[0], head[1], head[2], folder]);
    }
}

pub(super) fn commit(ctx: &Ctx, ids: &[String]) -> Result<(), String> {
    let folder = bare(&ctx.settings.places.requests).to_owned();
    crate::lists::rewrite(&ctx.root, &folder)?;
    git::run(&ctx.root, &["add", "--", &folder])?;
    let (first, last) = (&ids[0], &ids[ids.len() - 1]);
    let what = if first == last {
        first.clone()
    } else {
        format!("{first} to {last}")
    };
    git::run(
        &ctx.root,
        &[
            "commit",
            "-q",
            "-m",
            &format!("records: {what}"),
            "--",
            &folder,
        ],
    )
    .map(|_| ())
}

pub(super) fn checked(ctx: &Ctx) -> Result<(), String> {
    crate::branch::records::has_commit(&ctx.root)
        .map_err(|why| format!("{why}; the inbox is kept"))?;
    let main = &ctx.settings.branches.main;
    let on = git::current_branch(&ctx.root);
    if on != *main {
        return Err(format!(
            "the main checkout is on {on}, not {main}; the inbox is kept"
        ));
    }
    Ok(())
}

fn remove_all(files: &[PathBuf]) {
    for file in files {
        let _ = fs::remove_file(file);
    }
}

fn read_all(files: &[PathBuf]) -> Result<Vec<(String, String)>, String> {
    let mut all = Vec::new();
    for file in files {
        let bytes = fs::read(file).map_err(|e| format!("{}: {e}", file.display()))?;
        let name = file
            .file_name()
            .map_or(String::new(), |n| n.to_string_lossy().into_owned());
        all.push((name, String::from_utf8_lossy(&bytes).trim().to_owned()));
    }
    Ok(all)
}

fn settle(
    ctx: &Ctx,
    files: &[PathBuf],
    raws: &[(String, String)],
) -> Result<Option<Flushed>, String> {
    match flush_lines(ctx, raws) {
        Ok(done) => {
            remove_all(files);
            Ok(Some(done))
        }
        Err(why) => {
            revert(ctx, bare(&ctx.settings.places.requests));
            Err(format!(
                "{why}; {} message(s) stay in the inbox",
                raws.len()
            ))
        }
    }
}

pub fn run(cwd: &Path) -> Result<Option<Flushed>, String> {
    let Some(dir) = inbox::common_dir(cwd) else {
        return Ok(None);
    };
    if inbox::waiting(&dir).is_empty() {
        return Ok(None);
    }
    let ctx = Ctx::open(&request::home_of(&dir).ok_or("not a normal checkout")?)?;
    let _lock = Lock::acquire(&ctx.root)?;
    checked(&ctx)?;
    let files = inbox::waiting(&dir);
    let raws = read_all(&files)?;
    if raws.is_empty() {
        return Ok(None);
    }
    settle(&ctx, &files, &raws)
}

fn flush_lines(ctx: &Ctx, raws: &[(String, String)]) -> Result<Flushed, String> {
    let mut lines = Vec::new();
    for (name, raw) in raws {
        match parse(raw, name) {
            Ok(line) => lines.push(line),
            Err(why) => {
                eprintln!("{why}; kept in {}", inbox::FALLBACK);
                let beside = ctx.root.join(".git").join(inbox::FALLBACK);
                let _ = inbox::append(&beside, &format!("{raw}\n"));
            }
        }
    }
    lines.sort_by(|a, b| (&a.at, &a.name).cmp(&(&b.at, &b.name)));
    if lines.is_empty() {
        return Ok(Flushed {
            ids: Vec::new(),
            last_path: String::new(),
        });
    }
    let done = apply(ctx, &lines)?;
    commit(ctx, &done.ids)?;
    Ok(done)
}

pub fn quietly(cwd: &Path) {
    if let Err(why) = run(cwd) {
        eprintln!("requests not yet filed: {why}");
    }
}
