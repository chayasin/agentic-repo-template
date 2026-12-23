use super::land::with_tree;
use super::{Ctx, git, just_check, records};
use crate::branch::flow::RustAtLand;
use std::path::Path;

fn unmerged(path: &Path) -> Vec<String> {
    git::text(path, &["diff", "--name-only", "--diff-filter=U"])
        .lines()
        .map(str::to_owned)
        .collect()
}

fn resolve_generated(path: &Path) -> Result<bool, String> {
    let conflicted = unmerged(path);
    if conflicted.is_empty() {
        return Ok(false);
    }
    let generated = crate::lists::generated(path)?;
    if conflicted.iter().any(|p| !generated.contains(p)) {
        return Ok(false);
    }
    records::lists_in(path)?;
    if conflicted
        .iter()
        .chain(generated.iter())
        .any(|p| has_markers(&path.join(p)))
    {
        return Ok(false);
    }
    for file in generated.iter().filter(|p| path.join(p).exists()) {
        git::run(path, &["add", "--", file])?;
    }
    for file in &conflicted {
        git::run(path, &["add", "--", file])?;
    }
    Ok(true)
}

fn has_markers(file: &Path) -> bool {
    std::fs::read_to_string(file).is_ok_and(|text| {
        text.lines()
            .any(|l| l.starts_with("<<<<<<< ") || l.starts_with(">>>>>>> "))
    })
}

fn continue_rebase(path: &Path) -> bool {
    if git::ok(path, &["diff", "--cached", "--quiet"]) {
        return git::ok(path, &["rebase", "--skip"]);
    }
    std::process::Command::new("git")
        .args(["rebase", "--continue"])
        .current_dir(path)
        .env("GIT_EDITOR", "true")
        .env_remove("GIT_DIR")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_WORK_TREE")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

fn rebase_regenerating(path: &Path, onto: &str) -> Result<bool, String> {
    if git::ok(path, &["rebase", "-q", onto]) {
        return Ok(false);
    }
    for _ in 0..100 {
        if !resolve_generated(path)? {
            return Err("conflict".into());
        }
        if continue_rebase(path) {
            return Ok(true);
        }
    }
    Err("conflict".into())
}

fn same_outside_generated(path: &Path, old: (&str, &str), onto: &str) -> bool {
    let generated = crate::lists::generated(path).unwrap_or_default();
    let excluded: Vec<String> = generated.iter().map(|p| format!(":(exclude){p}")).collect();
    let diff = |from: &str, to: &str| {
        let mut args = vec!["diff", from, to, "--", "."];
        args.extend(excluded.iter().map(String::as_str));
        git::text(path, &args)
    };
    let old_diff = diff(old.0, old.1);
    !old_diff.is_empty() && old_diff == diff(onto, "HEAD")
}

pub(super) fn rebase_and_check(ctx: &Ctx, branch: &str, onto: &str) -> Result<(), String> {
    let scope = super::flow::profile_on(ctx, branch)?.rust_at_land;
    with_tree(ctx, branch, |path| {
        if !git::is_clean(path) {
            return Err(format!(
                "{branch} has uncommitted changes in {}",
                path.display()
            ));
        }
        let before = git::text(path, &["rev-parse", "HEAD"]);
        let base = git::text(path, &["merge-base", "HEAD", onto]);
        match rebase_regenerating(path, onto) {
            Ok(false) => super::review::carry_approval(path, &before),
            Ok(true) => {
                if same_outside_generated(path, (&base, &before), onto) {
                    super::review::carry_approval(path, &before);
                }
            }
            Err(_) => {
                git::ok(path, &["rebase", "--abort"]);
                return Err(format!(
                    "{branch} does not rebase cleanly onto {onto}; rebase it in {}, then land",
                    path.display()
                ));
            }
        }
        let part: &[&str] = match scope {
            RustAtLand::Scoped => &["changed", onto],
            RustAtLand::Always => &[],
        };
        just_check(path, part)
            .map_err(|out| format!("just check fails on {branch}; fix it, then land\n{out}"))
    })
}
