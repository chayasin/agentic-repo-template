use crate::branch::{Ctx, git, records};

pub fn rolled_back(ctx: &Ctx, why: &str) -> String {
    let paths = records::record_paths(ctx);
    let tail = || paths.iter().map(String::as_str);
    for head in [
        ["reset", "-q", "--"],
        ["checkout", "-q", "--"],
        ["clean", "-fdq", "--"],
    ] {
        let args: Vec<&str> = head.into_iter().chain(tail()).collect();
        let _ = git::run(&ctx.root, &args);
    }
    let args: Vec<&str> = ["status", "--porcelain", "--untracked-files=all", "--"]
        .into_iter()
        .chain(tail())
        .collect();
    match git::run(&ctx.root, &args) {
        Ok(left) if left.is_empty() => format!("{why}; rolled back"),
        Ok(left) => format!(
            "{why}; rolling back failed, still changed: {}",
            left.replace('\n', ", ")
        ),
        Err(e) => format!("{why}; rolling back could not be checked: {e}"),
    }
}
