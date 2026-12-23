use super::{Ctx, git};

pub use super::lookup::{find_task, startable_task, task_id};
use crate::check::header;
use crate::record::header as write;
use std::path::{Path, PathBuf};

pub struct Task {
    pub file: String,
    pub id: String,
    pub kind: String,
    pub alias: String,
    pub state: String,
    pub title: String,
    pub parent: String,
}

fn field(header: &serde_yaml_ng::Value, key: &str) -> String {
    header
        .get(key)
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_owned()
}

fn read_task(folder: &Path, file: &str) -> Option<Task> {
    let text = std::fs::read_to_string(folder.join(file)).ok()?;
    let block = header::split(&text).0.replace("---\n", "");
    let fields: serde_yaml_ng::Value = serde_yaml_ng::from_str(&block).ok()?;
    Some(Task {
        file: file.to_owned(),
        id: field(&fields, "id"),
        kind: field(&fields, "kind"),
        alias: field(&fields, "alias"),
        state: field(&fields, "state"),
        title: field(&fields, "title"),
        parent: field(&fields, "parent"),
    })
}

fn task_folder(ctx: &Ctx) -> PathBuf {
    ctx.root.join(&ctx.settings.places.tasks)
}

pub fn tasks(ctx: &Ctx) -> Vec<Task> {
    let folder = task_folder(ctx);
    let place = ctx.settings.places.tasks.trim_end_matches('/');
    crate::filing::task_files_under(&ctx.root, place)
        .iter()
        .filter_map(|name| read_task(&folder, name))
        .collect()
}

pub fn has_commit(dir: &Path) -> Result<(), String> {
    if git::ok(dir, &["rev-parse", "--verify", "--quiet", "HEAD"]) {
        return Ok(());
    }
    Err("there is no commit yet: make the first commit first, with an Owner-Approved: line".into())
}

pub fn on_clean_main(ctx: &Ctx) -> Result<(), String> {
    let main = &ctx.settings.branches.main;
    has_commit(&ctx.root)?;
    if git::current_branch(&ctx.root) != *main {
        return Err(format!(
            "run this in the main checkout, on {main}; records are written there only"
        ));
    }
    if !git::is_clean(&ctx.root) {
        return Err("the main checkout has uncommitted changes; commit them first".into());
    }
    Ok(())
}

pub fn lists(ctx: &Ctx) -> Result<(), String> {
    crate::lists::rewrite(&ctx.root, "").map(|_| ())
}

pub fn lists_in(dir: &Path) -> Result<(), String> {
    let out = std::process::Command::new("just")
        .arg("lists")
        .current_dir(dir)
        .env_remove("GIT_DIR")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_PREFIX")
        .output()
        .map_err(|e| format!("just lists: {e}"))?;
    if out.status.success() {
        return Ok(());
    }
    Err(format!(
        "just lists failed in {}: {}",
        dir.display(),
        String::from_utf8_lossy(&out.stderr).trim()
    ))
}

fn rewrite_header(
    ctx: &Ctx,
    task: &Task,
    change: impl FnOnce(&mut write::Fields),
) -> Result<(), String> {
    let path = task_folder(ctx).join(&task.file);
    let text = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let read = write::read(&text);
    let mut fields = read.fields;
    change(&mut fields);
    std::fs::write(&path, write::with_header(&fields, &read.body)).map_err(|e| e.to_string())?;
    lists(ctx)
}

pub fn claim(ctx: &Ctx, task: &Task) -> Result<(), String> {
    let today = crate::record::today();
    rewrite_header(ctx, task, |fields| {
        write::set(fields, "state", write::text("claimed"));
        write::set(fields, "started", write::text(&today));
    })
}

pub fn free(ctx: &Ctx, task: &Task) -> Result<(), String> {
    rewrite_header(ctx, task, |fields| {
        write::set(fields, "state", write::text("open"));
        write::remove(fields, "started");
    })
}

pub fn open_children(ctx: &Ctx, id: &str) -> Vec<Task> {
    tasks(ctx)
        .into_iter()
        .filter(|t| t.parent == id && !["done", "dropped"].contains(&t.state.as_str()))
        .collect()
}

pub fn close(ctx: &Ctx, id: &str, result: &str) -> Result<(), String> {
    let written = crate::record::task::close(ctx, id, result, &crate::record::today())?;
    if !written.note.is_empty() {
        eprintln!("warning: {id}{}", written.note);
    }
    Ok(())
}

pub fn record_paths(ctx: &Ctx) -> Vec<String> {
    let p = &ctx.settings.places;
    [
        &p.requests,
        &p.questions,
        &p.tasks,
        &p.requirements,
        &p.sessions,
        &p.status,
    ]
    .iter()
    .map(|x| x.trim_end_matches('/').to_owned())
    .chain(crate::record::requirement::map_path(&p.requirements))
    .filter(|x| ctx.root.join(x).exists())
    .collect()
}

pub fn stage(ctx: &Ctx) -> Result<Vec<String>, String> {
    let paths = record_paths(ctx);
    let mut args = vec!["add", "-A", "--"];
    args.extend(paths.iter().map(String::as_str));
    git::run(&ctx.root, &args)?;
    Ok(paths)
}

pub fn commit(ctx: &Ctx, message: &str) -> Result<bool, String> {
    let paths = stage(ctx)?;
    let tail = || paths.iter().map(String::as_str);
    let quiet: Vec<&str> = ["diff", "--cached", "--quiet", "--"]
        .into_iter()
        .chain(tail())
        .collect();
    if git::ok(&ctx.root, &quiet) {
        return Ok(false);
    }
    let args: Vec<&str> = ["commit", "-q", "-m", message, "--"]
        .into_iter()
        .chain(tail())
        .collect();
    git::run(&ctx.root, &args)?;
    Ok(true)
}
