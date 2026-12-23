use crate::branch::{Ctx, git};

fn oldest_day(ctx: &Ctx, extra: &[&str], path: &str) -> Option<String> {
    let name = path.rsplit('/').next().unwrap_or(path);
    let anywhere = format!(":(glob)**/{name}");
    let mut args = vec!["log", "--no-renames", "--format=%at"];
    args.extend(extra);
    args.extend(["--", &anywhere]);
    let out = git::text(&ctx.root, &args);
    let secs: i64 = out.lines().last()?.trim().parse().ok()?;
    Some(crate::record::date_of(secs.div_euclid(86_400)))
}

pub fn opened(ctx: &Ctx, path: &str) -> Option<String> {
    oldest_day(ctx, &["--diff-filter=A"], path)
}

pub fn started(ctx: &Ctx, path: &str) -> Option<String> {
    oldest_day(ctx, &["-G", "^state: \"?claimed\"?"], path)
}
