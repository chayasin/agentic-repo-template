use super::Ctx;
use super::records::{Task, tasks};

fn pick_task(ctx: &Ctx, id: &str) -> Result<Option<Task>, String> {
    let mut all = tasks(ctx);
    let ids = crate::ids::Ids::new(&ctx.settings, &ctx.root);
    let at = ids.pick(id, &all, |t| (t.id.as_str(), t.alias.as_str()))?;
    Ok(at.map(|i| all.swap_remove(i)))
}

pub fn find_task(ctx: &Ctx, id: &str) -> Result<Task, String> {
    pick_task(ctx, id)?.ok_or_else(|| format!("no task {id}"))
}

pub fn task_id(ctx: &Ctx, id: &str) -> Result<String, String> {
    Ok(pick_task(ctx, id)?.map_or_else(|| id.to_owned(), |t| t.id))
}

pub fn startable_task(ctx: &Ctx, id: &str) -> Result<Task, String> {
    let task = find_task(ctx, id)?;
    if task.state != "open" && task.state != "claimed" {
        return Err(format!(
            "{id} is {}; only an open or claimed task starts",
            task.state
        ));
    }
    Ok(task)
}
