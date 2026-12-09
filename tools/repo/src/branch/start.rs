use super::names::{hotfix_branch, slug_of_task_file, work_branch};
use super::{Ctx, git, records, release};
use std::path::PathBuf;

pub struct Started {
    pub branch: String,
    pub worktree: PathBuf,
    pub from: String,
}

fn refuse_existing(ctx: &Ctx, id: &str) -> Result<(), String> {
    let Some((name, _)) = super::land::branches_of(ctx, id)?.into_iter().next() else {
        return Ok(());
    };
    Err(format!(
        "the branch {name} exists already for {id}; start makes no second one. If its worktree is gone, run git worktree add <folder> {name} to reattach it, or just abandon {id} and delete the branch"
    ))
}

fn undo_start(ctx: &Ctx, claimed: Option<&records::Task>, branch: &str, why: &str) -> String {
    let mut failures = Vec::new();
    if git::branch_exists(&ctx.root, branch)
        && let Err(e) = git::run(&ctx.root, &["branch", "-D", "-q", branch])
    {
        failures.push(e);
    }
    if let Some(task) = claimed {
        let freed = records::free(ctx, task)
            .and_then(|()| records::commit(ctx, &format!("records: {} freed", task.id)));
        if let Err(e) = freed {
            failures.push(crate::record::rolled_back(ctx, &e));
        }
    }
    if failures.is_empty() {
        let note = if claimed.is_some() {
            "the task is open again"
        } else {
            "nothing was changed"
        };
        format!("{why}; the branch is removed and {note}")
    } else {
        format!("{why}; undoing the start failed: {}", failures.join("; "))
    }
}

fn open_branch(ctx: &Ctx, id: &str, branch: &str, from: &str) -> Result<Started, String> {
    let folder = git::worktree_folder(&ctx.root, &ctx.settings.branches.worktrees, id);
    let _lock = super::lock::Lock::acquire(&ctx.root)?;
    records::on_clean_main(ctx)?;
    refuse_existing(ctx, id)?;
    if folder.exists() {
        return Err(format!("{} exists already", folder.display()));
    }
    let task = records::startable_task(ctx, id)?;
    let claimed = task.state == "open";
    if claimed {
        records::claim(ctx, &task)
            .and_then(|()| records::commit(ctx, &format!("records: {id} claimed")))
            .map_err(|why| crate::record::rolled_back(ctx, &why))?;
    }
    let path = folder.to_string_lossy().into_owned();
    git::run(
        &ctx.root,
        &["worktree", "add", "-q", "-b", branch, &path, from],
    )
    .map_err(|why| undo_start(ctx, claimed.then_some(&task), branch, &why))?;
    Ok(Started {
        branch: branch.to_owned(),
        worktree: folder,
        from: from.to_owned(),
    })
}

pub fn start(ctx: &Ctx, id: &str, kind: &str) -> Result<Started, String> {
    records::on_clean_main(ctx)?;
    let types = &ctx.settings.branches.work_types;
    if !types.iter().any(|t| t == kind) {
        return Err(format!(
            "no branch type {kind}; the settings name {}",
            types.join(", ")
        ));
    }
    let slug = slug_of_task_file(&records::startable_task(ctx, id)?.file);
    let main = ctx.settings.branches.main.clone();
    open_branch(ctx, id, &work_branch(kind, id, &slug), &main)
}

pub fn hotfix(ctx: &Ctx, id: &str, line: &str) -> Result<Started, String> {
    records::on_clean_main(ctx)?;
    let Some(latest) = release::latest_of_line(&ctx.root, line) else {
        return Err(format!(
            "no release v{line}.0 to fix; a hotfix starts from one"
        ));
    };
    let release = format!("release/{line}");
    if !git::branch_exists(&ctx.root, &release) {
        git::run(&ctx.root, &["branch", &release, &latest.tag()])?;
    }
    let slug = slug_of_task_file(&records::startable_task(ctx, id)?.file);
    open_branch(ctx, id, &hotfix_branch(line, id, &slug), &release)
}
