use super::header;
use super::{Written, goals, text};
use crate::branch::{Ctx, records};

fn folder(ctx: &Ctx) -> String {
    super::task::folder(ctx)
}

fn place(ctx: &Ctx, goal: &str, id: &str) -> Result<(), String> {
    let all = records::tasks(ctx);
    goals::placeable(&all, id, goal)?;
    let task = records::find_task(ctx, id)?;
    let path = format!("{}/{}", folder(ctx), task.file);
    let read = header::read(&text::read(&ctx.root, &path)?);
    let mut fields = read.fields;
    header::set(&mut fields, "parent", header::text(goal));
    text::replace(&ctx.root, &path, &header::with_header(&fields, &read.body))?;
    goals::make_goal(ctx, goal)
}

pub fn set(ctx: &Ctx, goal: &str, ids: &[&str]) -> Result<Written, String> {
    for id in ids {
        if id.starts_with("--") {
            return Err(format!(
                "unknown flag {id}; parent takes a goal and task IDs"
            ));
        }
        place(ctx, goal, id)?;
    }
    Ok(Written {
        path: folder(ctx),
        message: format!("{goal} holds {}", ids.join(", ")),
        note: String::new(),
    })
}
