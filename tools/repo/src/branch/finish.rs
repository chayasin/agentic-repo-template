use super::{Ctx, git, records};

pub(super) fn pick(ctx: &Ctx, commit: &str) -> Result<String, String> {
    if !git::ok(&ctx.root, &["cherry-pick", "-x", commit]) {
        git::ok(&ctx.root, &["cherry-pick", "--abort"]);
        return Err(format!(
            "the hotfix {commit} is on its release line but conflicts on main; main is unchanged; pick it in {} with git cherry-pick -x {commit}, resolve it, then close the task with just done",
            ctx.root.display()
        ));
    }
    git::run(&ctx.root, &["rev-parse", "--short", "HEAD"])
}

fn record_done(ctx: &Ctx, id: &str, result: &str) -> Result<(), String> {
    records::close(ctx, id, result)?;
    records::lists_in(&ctx.root)?;
    records::commit(ctx, &format!("records: {id} done")).map(|_| ())
}

pub(super) fn close_out(ctx: &Ctx, id: &str, result: &str, name: &str) -> Result<(), String> {
    record_done(ctx, id, result).map_err(|why| crate::record::rolled_back(ctx, &why))?;
    remove_branch(ctx, name)
}

pub(super) fn remove_branch(ctx: &Ctx, name: &str) -> Result<(), String> {
    if let Some(tree) = git::tree_of(&ctx.root, name) {
        let path = tree.to_string_lossy();
        git::run(&ctx.root, &["worktree", "remove", "--force", &path])?;
    }
    git::run(&ctx.root, &["branch", "-D", "-q", name]).map(|_| ())
}
