use super::names::{hotfix_branch, slug_of_task_file, work_branch};
use super::{Ctx, git, records, release};
use std::path::PathBuf;

pub struct Started {
    pub branch: String,
    pub worktree: PathBuf,
    pub from: String,
}

fn open_branch(ctx: &Ctx, id: &str, branch: &str, from: &str) -> Result<Started, String> {
    let folder = git::worktree_folder(&ctx.root, &ctx.settings.branches.worktrees, id);
    {
        let _lock = super::lock::Lock::acquire(&ctx.root)?;
        records::on_clean_main(ctx)?;
        if git::branch_exists(&ctx.root, branch) {
            return Err(format!("the branch {branch} exists already"));
        }
        let task = records::open_task(ctx, id)?;
        records::claim(ctx, &task)?;
        records::commit(ctx, &format!("records: {id} claimed"))?;
    }
    let path = folder.to_string_lossy().into_owned();
    git::run(
        &ctx.root,
        &["worktree", "add", "-q", "-b", branch, &path, from],
    )?;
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
    let slug = slug_of_task_file(&records::open_task(ctx, id)?.file);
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
    let slug = slug_of_task_file(&records::open_task(ctx, id)?.file);
    open_branch(ctx, id, &hotfix_branch(line, id, &slug), &release)
}
