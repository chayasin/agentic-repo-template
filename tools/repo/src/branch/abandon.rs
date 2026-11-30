use super::{Ctx, records};

pub fn abandon(ctx: &Ctx, id: &str) -> Result<String, String> {
    let _lock = super::lock::Lock::acquire(&ctx.root)?;
    records::on_clean_main(ctx)?;
    let task = records::find_task(ctx, id)?;
    if task.state != "claimed" {
        return Err(format!(
            "{id} is {}; only a claimed task is freed",
            task.state
        ));
    }
    let freed = records::free(ctx, &task)
        .and_then(|()| records::commit(ctx, &format!("records: {id} freed")));
    freed.map_err(|why| crate::record::rolled_back(ctx, &why))?;
    Ok(format!(
        "{id} is open again; its branch and worktree stay, start the task again once they are removed"
    ))
}
