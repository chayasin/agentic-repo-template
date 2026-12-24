mod dates;

use super::header::{self, Fields};
use super::task::{self, Spec};
use super::{Written, text};
use crate::branch::Ctx;
use crate::filing;

struct File {
    path: String,
    fields: Fields,
    body: String,
}

fn files(ctx: &Ctx) -> Result<Vec<File>, String> {
    let folder = task::folder(ctx);
    let names = filing::task_files_under(&ctx.root, &folder);
    names
        .iter()
        .map(|name| {
            let path = format!("{folder}/{name}");
            let read = header::read(&text::read(&ctx.root, &path)?);
            Ok(File {
                path,
                fields: read.fields,
                body: read.body,
            })
        })
        .collect()
}

fn save(ctx: &Ctx, file: &File) -> Result<(), String> {
    text::replace(
        &ctx.root,
        &file.path,
        &header::with_header(&file.fields, &file.body),
    )
}

fn goal_for(ctx: &Ctx, milestone: &str, name: &str, date: &str) -> Result<String, String> {
    let body = format!(
        "The goal \"{name}\", made from the group of that name in the settings and the tasks' headers.\n"
    );
    let spec = Spec {
        kind: "goal",
        milestone,
        title: name,
        from: &[],
        serves: &[],
        undoes: &[],
        parent: None,
        opened: date,
        blocked_by: &[],
        body: Some(&body),
    };
    Ok(task::create(ctx, &spec)?.0)
}

fn groups_to_goals(ctx: &Ctx, all: &mut [File], date: &str) -> Result<usize, String> {
    let mut made: Vec<(String, String, String)> = Vec::new();
    for file in all.iter_mut() {
        let name = header::get(&file.fields, "group");
        if name.is_empty() {
            continue;
        }
        let milestone = header::get(&file.fields, "milestone");
        let known = made.iter().find(|(m, n, _)| *m == milestone && *n == name);
        let goal = match known {
            Some((_, _, id)) => id.clone(),
            None => {
                let id = goal_for(ctx, &milestone, &name, date)?;
                made.push((milestone, name, id.clone()));
                id
            }
        };
        header::remove(&mut file.fields, "group");
        header::set(&mut file.fields, "parent", header::text(&goal));
        save(ctx, file)?;
    }
    Ok(made.len())
}

fn fill(ctx: &Ctx, file: &mut File, key: &str, found: Option<String>) -> Result<bool, String> {
    let Some(day) = found else { return Ok(false) };
    header::set(&mut file.fields, key, header::text(&day));
    save(ctx, file)?;
    Ok(true)
}

fn fill_dates(ctx: &Ctx, all: &mut [File], date: &str) -> Result<usize, String> {
    let mut filled = 0;
    for file in all.iter_mut() {
        if header::get(&file.fields, "opened").is_empty() {
            let found = dates::opened(ctx, &file.path).or_else(|| Some(date.to_owned()));
            filled += usize::from(fill(ctx, file, "opened", found)?);
        }
        let state = header::get(&file.fields, "state");
        let ever = ["claimed", "done", "dropped"].contains(&state.as_str());
        if ever && header::get(&file.fields, "started").is_empty() {
            let never = Some(header::get(&file.fields, "done")).filter(|d| !d.is_empty());
            let found = dates::started(ctx, &file.path).or(never);
            filled += usize::from(fill(ctx, file, "started", found)?);
        }
    }
    Ok(filled)
}

pub fn migrate(ctx: &Ctx, date: &str) -> Result<Written, String> {
    let mut all = files(ctx)?;
    let goals = groups_to_goals(ctx, &mut all, date)?;
    let mut all = files(ctx)?;
    let filled = fill_dates(ctx, &mut all, date)?;
    Ok(Written {
        path: task::folder(ctx),
        message: "tasks tracked as a tree: groups to goals, opened and started dates".into(),
        note: format!("; {goals} goals made from groups, {filled} dates filled"),
    })
}
