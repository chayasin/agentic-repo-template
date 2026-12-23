use super::finish::{close_out, pick, remove_branch};
use super::names::{Branch, parse};
use super::{Ctx, git, records};
use std::path::{Path, PathBuf};

pub struct Landed {
    pub branch: String,
    pub commit: String,
    pub onto: String,
    pub picked: Option<String>,
}

pub(super) fn branches_of(ctx: &Ctx, id: &str) -> Result<Vec<(String, Branch)>, String> {
    let known = super::names::Known::of(ctx);
    Ok(git::local_branches(&ctx.root)?
        .into_iter()
        .map(|name| {
            let branch = parse(&name, &known);
            (name, branch)
        })
        .filter(|(_, b)| b.id() == Some(id))
        .collect())
}

pub(super) fn onto_of(ctx: &Ctx, branch: &Branch) -> String {
    match branch {
        Branch::Hotfix { line, .. } => format!("release/{line}"),
        _ => ctx.settings.branches.main.clone(),
    }
}

pub(super) fn branch_of(ctx: &Ctx, id: &str) -> Result<(String, Branch), String> {
    let mut found = branches_of(ctx, id)?;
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

pub(super) fn with_tree<T>(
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

struct Closing<'a> {
    id: &'a str,
    result: &'a str,
}

struct Commit<'a> {
    message: &'a str,
    closing: Option<Closing<'a>>,
}

fn squash(ctx: &Ctx, branch: &str, onto: &str, commit: &Commit) -> Result<String, String> {
    with_tree(ctx, onto, |path| {
        git::run(path, &["merge", "--squash", "-q", branch])?;
        if git::ok(path, &["diff", "--cached", "--quiet"]) {
            return Err(format!("{branch} changes nothing"));
        }
        commit_squash(ctx, path, onto, commit).map_err(|why| {
            let _ = git::run(path, &["reset", "-q", "--hard", "HEAD"]);
            crate::record::rolled_back(ctx, &why)
        })
    })
}

fn commit_squash(ctx: &Ctx, path: &Path, onto: &str, commit: &Commit) -> Result<String, String> {
    if *onto == ctx.settings.branches.main {
        if let Some(done) = &commit.closing {
            records::close(ctx, done.id, done.result)?;
        }
        let here = Ctx::open(path)?;
        records::lists_in(path)?;
        records::stage(&here)?;
    }
    let message = crate::adapt::land_lines::with_warnings(path, commit.message)?;
    git::run(path, &["commit", "-q", "-m", &message])?;
    git::run(path, &["rev-parse", "--short", "HEAD"])
}

pub enum Failure {
    Before(String),
    After {
        commit: String,
        onto: String,
        why: String,
        closed: bool,
    },
}

struct Squashed {
    _lock: super::lock::Lock,
    name: String,
    onto: String,
    hotfix: bool,
    commit: String,
}

fn squashed(ctx: &Ctx, id: &str, result: &str) -> Result<Squashed, String> {
    records::on_clean_main(ctx)?;
    let task = records::find_task(ctx, id)?;
    let (name, branch) = branch_of(ctx, id)?;
    let hotfix = matches!(branch, Branch::Hotfix { .. });
    let onto = onto_of(ctx, &branch);
    if !hotfix {
        crate::record::task::refuse_open_children(ctx, id)?;
    }
    super::review::require_approval(ctx, id, &name)?;
    super::rebase::rebase_and_check(ctx, &name, &onto)?;
    let lock = super::lock::Lock::acquire(&ctx.root)?;
    super::current::still_current(ctx, &name, &onto)?;
    super::review::require_approval(ctx, id, &name)?;
    let message = crate::adapt::land_lines::message(
        (&task.id, &task.title),
        &crate::adapt::messages_between(&ctx.root, &onto, &name),
    );
    let closing = (!hotfix).then_some(Closing { id, result });
    let commit = squash(
        ctx,
        &name,
        &onto,
        &Commit {
            message: &message,
            closing,
        },
    )?;
    Ok(Squashed {
        _lock: lock,
        name,
        onto,
        hotfix,
        commit,
    })
}

pub fn land(ctx: &Ctx, id: &str, result: &str) -> Result<Landed, Failure> {
    let wait = std::time::Duration::from_secs(ctx.settings.branches.land_wait_minutes * 60);
    let _turn = super::lock::Lock::lander(&ctx.root, wait).map_err(Failure::Before)?;
    let done = squashed(ctx, id, result).map_err(Failure::Before)?;
    let (commit, onto) = (done.commit.clone(), done.onto.clone());
    let after = |why: String, closed: bool| Failure::After {
        commit: commit.clone(),
        onto: onto.clone(),
        why,
        closed,
    };
    let picked = if done.hotfix {
        let picked = pick(ctx, &commit).map_err(|why| after(why, false))?;
        let cited = format!("{commit}, picked onto main as {picked}");
        close_out(ctx, id, &format!("{result} ({cited})"), &done.name)
            .map_err(|why| after(why, false))?;
        Some(picked)
    } else {
        remove_branch(ctx, &done.name).map_err(|why| after(why, true))?;
        None
    };
    Ok(Landed {
        branch: done.name,
        commit,
        onto,
        picked,
    })
}
