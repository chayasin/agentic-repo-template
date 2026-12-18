use super::{Ctx, git, records};

pub(super) fn still_current(ctx: &Ctx, name: &str, onto: &str) -> Result<(), String> {
    records::on_clean_main(ctx)?;
    if git::ok(&ctx.root, &["merge-base", "--is-ancestor", onto, name])
        || moved_by_records_only(ctx, name, onto)
    {
        return Ok(());
    }
    Err(format!(
        "{onto} moved while {name} was being checked; land it again"
    ))
}

fn changed(ctx: &Ctx, from: &str, to: &str) -> Vec<String> {
    git::text(
        &ctx.root,
        &[
            "diff",
            "--name-only",
            "--no-renames",
            &format!("{from}..{to}"),
        ],
    )
    .lines()
    .map(str::to_owned)
    .collect()
}

fn moved_by_records_only(ctx: &Ctx, name: &str, onto: &str) -> bool {
    let base = git::text(&ctx.root, &["merge-base", onto, name]);
    if base.is_empty() {
        return false;
    }
    let moved = changed(ctx, &base, onto);
    let touched = changed(ctx, &base, name);
    let places = records::record_paths(ctx);
    let generated = crate::lists::generated(&ctx.root).unwrap_or_default();
    let record = |path: &String| {
        generated.contains(path)
            || places
                .iter()
                .any(|p| path == p || path.starts_with(&format!("{p}/")))
    };
    !moved.is_empty() && moved.iter().all(record) && !moved.iter().any(|p| touched.contains(p))
}
