use super::changes::Changes;
use super::land::{branch_of, onto_of};
use super::{Ctx, git};
use crate::adapt::verdict::{self, Counts};

const REF: &str = "review";

fn head(ctx: &Ctx, name: &str) -> Result<String, String> {
    git::run(&ctx.root, &["rev-parse", &format!("refs/heads/{name}")])
}

fn verdict_of(ctx: &Ctx, commit: &str) -> String {
    let note = git::text(&ctx.root, &["notes", "--ref", REF, "show", commit]);
    verdict::first_word(&note).to_owned()
}

fn full_check(ctx: &Ctx, name: &str) -> Result<(), String> {
    super::land::with_tree(ctx, name, |path| {
        if !git::is_clean(path) {
            return Err(format!(
                "{name} has uncommitted changes in {}; commit them, then review",
                path.display()
            ));
        }
        super::just_check(path, &[]).map_err(|out| {
            format!("{name} fails just check, and this profile approves a green one only\n{out}")
        })
    })
}

pub fn review(ctx: &Ctx, id: &str, verdict: &str, notes: &str) -> Result<String, String> {
    if !["approve", "changes"].contains(&verdict) {
        return Err(format!(
            "the verdict is approve or changes, not {verdict}; usage: review <task ID> approve|changes \"<notes>\""
        ));
    }
    let (name, _) = branch_of(ctx, id)?;
    let commit = head(ctx, &name)?;
    let profile = super::flow::profile_on(ctx, &name)?;
    let counts = counted(ctx, id, &commit, notes)?;
    if verdict == "changes" && counts.round > profile.review_rounds {
        return Err(format!(
            "{} has had {} reviews, the most this profile allows (reviewRounds {}); past it only approve is written: the coordinator asks the owner or splits the task",
            counts.task,
            counts.round - 1,
            profile.review_rounds
        ));
    }
    if let Some(why) = verdict::problem(verdict, &counts) {
        return Err(why);
    }
    if verdict == "approve" && profile.full_check_before_review {
        full_check(ctx, &name)?;
    }
    let first = verdict::line(verdict, &counts);
    let note = format!("{first}\n{notes}");
    git::run(
        &ctx.root,
        &["notes", "--ref", REF, "add", "-f", "-m", &note, &commit],
    )?;
    let short = &commit[..commit.len().min(7)];
    Ok(format!("{name} at {short}: {first}"))
}

fn counted(ctx: &Ctx, id: &str, commit: &str, notes: &str) -> Result<Counts, String> {
    let task = super::lookup::task_id(ctx, id)?;
    let (must, should) = verdict::findings(notes);
    let round = crate::adapt::last_round(&ctx.root, &task, commit) + 1;
    Ok(Counts {
        task,
        round,
        must,
        should,
        carried_from: None,
    })
}

fn own_commits(ctx: &Ctx, name: &str, commit: &str) -> Vec<String> {
    let log = git::text(
        &ctx.root,
        &[
            "reflog",
            "show",
            "--format=%H",
            &format!("refs/heads/{name}"),
        ],
    );
    let mut seen = Vec::new();
    for old in log.lines().filter(|l| *l != commit) {
        if !seen.iter().any(|s| s == old) {
            seen.push(old.to_owned());
        }
    }
    seen
}

fn earlier_approval(
    changes: &Changes,
    candidates: &[String],
    commit: &str,
    base: &str,
) -> Option<(String, String)> {
    let root = &changes.ctx.root;
    candidates
        .iter()
        .filter(|old| verdict_of(changes.ctx, old) == "approve")
        .filter(|old| !git::ok(root, &["merge-base", "--is-ancestor", old, commit]))
        .find(|old| {
            let old_base = git::text(root, &["merge-base", old, commit]);
            !old_base.is_empty() && changes.same((&old_base, old), (base, commit))
        })
        .map(|old| {
            let note = git::text(root, &["notes", "--ref", REF, "show", old]);
            (old.clone(), note)
        })
}

pub fn reapprove(ctx: &Ctx, id: &str, why: &str) -> Result<String, String> {
    if why.trim().is_empty() {
        return Err("usage: reapprove <task ID> \"<what changed in the rebase and why>\"".into());
    }
    let (name, branch) = branch_of(ctx, id)?;
    let commit = head(ctx, &name)?;
    if verdict_of(ctx, &commit) == "approve" {
        return Err(format!("{name} at {} is approved already", &commit[..7]));
    }
    let base = git::run(&ctx.root, &["merge-base", &commit, &onto_of(ctx, &branch)])?;
    let refused = || {
        format!(
            "no approved commit of {id} has the same changes as {name} at {}; its diff changed beyond a rebase, so a reviewer runs just review {id} approve \"<notes>\"",
            &commit[..7]
        )
    };
    let changes = Changes {
        ctx,
        excluded: crate::lists::generated(&ctx.root)?
            .iter()
            .map(|p| format!(":(exclude){p}"))
            .collect(),
    };
    let own = own_commits(ctx, &name, &commit);
    let (old, note) = earlier_approval(&changes, &own, &commit, &base).ok_or_else(refused)?;
    let carried = format!(
        "{}\nreapproved at {}, from {}: {why}",
        verdict::carry(note.trim_end(), &old),
        &commit[..7],
        &old[..7]
    );
    git::run(
        &ctx.root,
        &["notes", "--ref", REF, "add", "-f", "-m", &carried, &commit],
    )?;
    Ok(format!(
        "{name} at {}: approve, carried from {}",
        &commit[..7],
        &old[..7]
    ))
}

pub(super) fn approved(ctx: &Ctx, name: &str) -> bool {
    head(ctx, name).is_ok_and(|commit| verdict_of(ctx, &commit) == "approve")
}

pub fn carry_approval(tree: &std::path::Path, before: &str) {
    let after = git::text(tree, &["rev-parse", "HEAD"]);
    if after == before {
        return;
    }
    let note = git::text(tree, &["notes", "--ref", REF, "show", before]);
    if !note.is_empty() {
        let carried = verdict::carry(&note, before);
        git::ok(
            tree,
            &["notes", "--ref", REF, "add", "-f", "-m", &carried, &after],
        );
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
            "{name} at {} has no approval; a reviewer runs just review {id} approve \"<notes>\" first (a new commit needs a new review; after a rebase that only resolved a conflict, just reapprove {id} \"<why>\")",
            &commit[..7]
        )),
    }
}
