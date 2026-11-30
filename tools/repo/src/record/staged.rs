use crate::branch::{Ctx, git};
use std::path::Path;

const TOOL: [&str; 3] = ["tools/repo/", "justfile", ".github/"];

fn touches_tool(path: &str) -> bool {
    TOOL.iter().any(|t| path.starts_with(t))
}

pub fn tool_untouched(here: &Path) -> bool {
    let Ok(ctx) = Ctx::open(here) else {
        return false;
    };
    let Ok(out) = git::staged_names(&ctx.root) else {
        return false;
    };
    let paths: Vec<&str> = out.lines().filter(|l| !l.is_empty()).collect();
    !paths.is_empty() && !paths.iter().any(|p| touches_tool(p))
}

pub fn run() -> i32 {
    let here = std::env::current_dir().unwrap_or_default();
    i32::from(!tool_untouched(&here))
}
