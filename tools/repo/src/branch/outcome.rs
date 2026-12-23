use super::{Ctx, arg, git, land};
use std::path::Path;

fn landed(id: &str, l: &land::Landed) -> String {
    let picked = l
        .picked
        .as_ref()
        .map_or(String::new(), |p| format!(", picked onto main as {p}"));
    format!(
        "{} landed on {} as {}{picked}\nlanded {id} as {}",
        l.branch, l.onto, l.commit, l.commit
    )
}

pub(super) fn land_command(here: &Path, args: &[String]) -> Result<String, String> {
    let id = arg(args, 0).map_err(|e| not_landed(&e))?;
    let result = arg(args, 1).map_err(|e| not_landed(&e))?;
    let ctx = Ctx::open(&git::main_tree(here)).map_err(|e| not_landed(&e))?;
    match land::land(&ctx, id, result) {
        Ok(done) => Ok(landed(id, &done)),
        Err(land::Failure::Before(why)) => Err(not_landed(&why)),
        Err(land::Failure::After {
            commit,
            onto,
            why,
            closed,
        }) => {
            let (step, output) = why.split_once('\n').unwrap_or((&why, ""));
            let rest = if closed {
                format!(
                    "{id} is closed; remove its branch and worktree by hand once the cause above is fixed"
                )
            } else {
                format!(
                    "closing the task failed; finish it with just done {id} \"<result>\" once the cause above is fixed"
                )
            };
            Err(format!(
                "failed step: after landing {id}: {step}\n{output}\nlanded {id} as {commit} on {onto}, but {rest}"
            ))
        }
    }
}

fn not_landed(why: &str) -> String {
    let (step, output) = why.split_once('\n').unwrap_or((why, ""));
    if output.trim().is_empty() {
        return format!("not landed: {step}");
    }
    format!("failed step: {step}\n{output}\nnot landed: {step}")
}
