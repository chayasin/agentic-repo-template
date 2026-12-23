use super::task::folder;
use crate::branch::Ctx;
use crate::filing;

pub fn next_number(ctx: &Ctx) -> u64 {
    let files = filing::task_files_under(&ctx.root, &folder(ctx));
    let top = files
        .iter()
        .filter_map(|f| filing::task_parts(f))
        .map(|(_, n)| n)
        .max();
    top.unwrap_or(0) + 1
}

pub fn known_kind(ctx: &Ctx, kind: &str) -> Result<(), String> {
    let kinds = crate::ids::kinds(&ctx.settings, &ctx.root);
    if kinds.iter().any(|k| k == kind) {
        return Ok(());
    }
    Err(format!(
        "no kind {kind}; the kinds are {}",
        kinds.join(", ")
    ))
}
