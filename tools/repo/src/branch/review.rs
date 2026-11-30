use super::land::branch_of;
use super::{Ctx, git};

const REF: &str = "review";

fn head(ctx: &Ctx, name: &str) -> Result<String, String> {
    git::run(&ctx.root, &["rev-parse", &format!("refs/heads/{name}")])
}

fn verdict_of(ctx: &Ctx, commit: &str) -> String {
    let note = git::text(&ctx.root, &["notes", "--ref", REF, "show", commit]);
    note.lines().next().unwrap_or("").to_owned()
}

pub fn review(ctx: &Ctx, id: &str, verdict: &str, notes: &str) -> Result<String, String> {
    if !["approve", "changes"].contains(&verdict) {
        return Err(format!(
            "the verdict is approve or changes, not {verdict}; usage: review <task ID> approve|changes \"<notes>\""
        ));
    }
    let (name, _) = branch_of(ctx, id)?;
    let commit = head(ctx, &name)?;
    let note = format!("{verdict}\n{notes}");
    git::run(
        &ctx.root,
        &["notes", "--ref", REF, "add", "-f", "-m", &note, &commit],
    )?;
    let short = &commit[..commit.len().min(7)];
    Ok(format!("{name} at {short}: {verdict}"))
}

pub fn carry_approval(tree: &std::path::Path, before: &str) {
    let after = git::text(tree, &["rev-parse", "HEAD"]);
    if after != before {
        git::ok(tree, &["notes", "--ref", REF, "copy", "-f", before, &after]);
    }
}

pub fn require_approval(ctx: &Ctx, id: &str, name: &str) -> Result<(), String> {
    let commit = head(ctx, name)?;
    match verdict_of(ctx, &commit).as_str() {
        "approve" => Ok(()),
        "changes" => Err(format!(
            "the review of {name} at {} asks for changes; fix them, then a reviewer runs just review {id} approve \"<notes>\"",
            &commit[..7]
        )),
        _ => Err(format!(
            "{name} at {} has no approval; a reviewer runs just review {id} approve \"<notes>\" first (a new commit needs a new review)",
            &commit[..7]
        )),
    }
}
