use super::names::{Branch, parse};
use super::{Ctx, git, just_check, records};
use std::path::{Path, PathBuf};

pub struct Landed {
    pub branch: String,
    pub commit: String,
    pub onto: String,
    pub picked: Option<String>,
}

pub(super) fn branch_of(ctx: &Ctx, id: &str) -> Result<(String, Branch), String> {
    let mut found: Vec<(String, Branch)> = git::local_branches(&ctx.root)?
        .into_iter()
        .map(|name| {
            let branch = parse(&name, &ctx.settings.branches);
            (name, branch)
        })
        .filter(|(_, b)| b.id() == Some(id))
        .collect();
    if found.len() != 1 {
        return Err(format!(
            "{id} needs exactly one work or hotfix branch; found {}",
            found.len()
        ));
    }
    Ok(found.remove(0))
}

fn scratch() -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    std::env::temp_dir().join(format!("land-{}-{nanos}", std::process::id()))
}

fn with_tree<T>(
    ctx: &Ctx,
    branch: &str,
    work: impl FnOnce(&Path) -> Result<T, String>,
) -> Result<T, String> {
    if let Some(existing) = git::tree_of(&ctx.root, branch) {
        return work(&existing);
    }
    let path = scratch();
    let text = path.to_string_lossy().into_owned();
    git::run(&ctx.root, &["worktree", "add", "-q", &text, branch])?;
    let result = work(&path);
    let _ = git::run(&ctx.root, &["worktree", "remove", "--force", &text]);
    let _ = std::fs::remove_dir_all(&path);
    result
}

fn rebase_and_check(ctx: &Ctx, branch: &str, onto: &str) -> Result<(), String> {
    with_tree(ctx, branch, |path| {
        if !git::is_clean(path) {
            return Err(format!(
                "{branch} has uncommitted changes in {}",
                path.display()
            ));
        }
        let before = git::text(path, &["rev-parse", "HEAD"]);
        if !git::ok(path, &["rebase", "-q", onto]) {
            git::ok(path, &["rebase", "--abort"]);
            return Err(format!(
                "{branch} does not rebase cleanly onto {onto}; rebase it in {}, then land",
                path.display()
            ));
        }
        super::review::carry_approval(path, &before);
        if !just_check(path) {
            return Err(format!("just check fails on {branch}; fix it, then land"));
        }
        Ok(())
    })
}

fn squash(ctx: &Ctx, branch: &str, onto: &str, message: &str) -> Result<String, String> {
    with_tree(ctx, onto, |path| {
        git::run(path, &["merge", "--squash", "-q", branch])?;
        if git::ok(path, &["diff", "--cached", "--quiet"]) {
            return Err(format!("{branch} changes nothing"));
        }
        warn_if_big(ctx, path, branch);
        let made = commit_squash(ctx, path, onto, message);
        if made.is_err() {
            let _ = git::run(path, &["reset", "-q", "--hard", "HEAD"]);
        }
        made
    })
}

fn warn_if_big(ctx: &Ctx, path: &Path, branch: &str) {
    let lines = git::text(path, &["diff", "--cached", "--numstat"])
        .lines()
        .filter_map(|l| {
            let mut cols = l.split('\t');
            Some(cols.next()?.parse::<usize>().ok()? + cols.next()?.parse::<usize>().ok()?)
        })
        .sum::<usize>();
    let max = ctx.settings.branches.max_diff_lines;
    if lines > max {
        eprintln!(
            "warning: {branch} changes {lines} lines, over maxDiffLines ({max}); cut the task smaller next time"
        );
    }
}

fn commit_squash(ctx: &Ctx, path: &Path, onto: &str, message: &str) -> Result<String, String> {
    if *onto == ctx.settings.branches.main {
        let here = Ctx::open(path)?;
        records::lists_in(path)?;
        records::stage(&here)?;
    }
    git::run(path, &["commit", "-q", "-m", message])?;
    git::run(path, &["rev-parse", "--short", "HEAD"])
}

fn pick(ctx: &Ctx, commit: &str) -> Result<String, String> {
    if !git::ok(&ctx.root, &["cherry-pick", "-x", commit]) {
        git::ok(&ctx.root, &["cherry-pick", "--abort"]);
        return Err(format!(
            "the hotfix {commit} is on its release line but conflicts on main; main is unchanged; pick it in {} with git cherry-pick -x {commit}, resolve it, then close the task with just done",
            ctx.root.display()
        ));
    }
    git::run(&ctx.root, &["rev-parse", "--short", "HEAD"])
}

fn still_current(ctx: &Ctx, name: &str, onto: &str) -> Result<(), String> {
    records::on_clean_main(ctx)?;
    if git::ok(&ctx.root, &["merge-base", "--is-ancestor", onto, name]) {
        return Ok(());
    }
    Err(format!(
        "{onto} moved while {name} was being checked; land it again"
    ))
}

fn record_done(ctx: &Ctx, id: &str, result: &str) -> Result<(), String> {
    records::close(ctx, id, result)?;
    records::lists_in(&ctx.root)?;
    records::commit(ctx, &format!("records: {id} done")).map(|_| ())
}

fn close_out(ctx: &Ctx, id: &str, result: &str, name: &str) -> Result<(), String> {
    record_done(ctx, id, result).map_err(|why| crate::record::rolled_back(ctx, &why))?;
    if let Some(tree) = git::tree_of(&ctx.root, name) {
        let path = tree.to_string_lossy();
        git::run(&ctx.root, &["worktree", "remove", "--force", &path])?;
    }
    git::run(&ctx.root, &["branch", "-D", "-q", name]).map(|_| ())
}

pub fn land(ctx: &Ctx, id: &str, result: &str) -> Result<Landed, String> {
    records::on_clean_main(ctx)?;
    let task = records::find_task(ctx, id)?;
    let (name, branch) = branch_of(ctx, id)?;
    let hotfix = matches!(branch, Branch::Hotfix { .. });
    let onto = match &branch {
        Branch::Hotfix { line, .. } => format!("release/{line}"),
        _ => ctx.settings.branches.main.clone(),
    };
    super::review::require_approval(ctx, id, &name)?;
    rebase_and_check(ctx, &name, &onto)?;
    let _lock = super::lock::Lock::acquire(&ctx.root)?;
    still_current(ctx, &name, &onto)?;
    super::review::require_approval(ctx, id, &name)?;
    let message = format!("{} {}\n\nTask: {}", task.id, task.title, task.id);
    let commit = squash(ctx, &name, &onto, &message)?;
    let picked = if hotfix {
        Some(pick(ctx, &commit)?)
    } else {
        None
    };
    let cited = picked.as_ref().map_or(commit.clone(), |p| {
        format!("{commit}, picked onto main as {p}")
    });
    close_out(ctx, id, &format!("{result} ({cited})"), &name)?;
    Ok(Landed {
        branch: name,
        commit,
        onto,
        picked,
    })
}
