use crate::branch::{Ctx, git};
use std::path::Path;

const TOOL: [&str; 5] = [
    "tools/",
    ".cargo/",
    "justfile",
    ".github/",
    "docs/conventions/settings.yaml",
];

fn touches_tool(path: &str) -> bool {
    TOOL.iter().any(|t| path.starts_with(t))
}

fn untouched(names: &str) -> bool {
    let paths: Vec<&str> = names.lines().filter(|l| !l.is_empty()).collect();
    !paths.is_empty() && !paths.iter().any(|p| touches_tool(p))
}

pub fn tool_untouched(here: &Path) -> bool {
    let Ok(ctx) = Ctx::open(here) else {
        return false;
    };
    git::staged_names(&ctx.root).is_ok_and(|names| untouched(&names))
}

pub fn untouched_since(here: &Path, base: &str) -> bool {
    git::run(
        here,
        &[
            "diff",
            "--name-only",
            "--no-renames",
            &format!("{base}...HEAD"),
        ],
    )
    .is_ok_and(|names| untouched(&names))
}

pub fn run(args: &[String]) -> i32 {
    let here = std::env::current_dir().unwrap_or_default();
    let clear = match args {
        [flag, base] if flag == "--since" => untouched_since(&here, base),
        _ => tool_untouched(&here),
    };
    i32::from(!clear)
}

#[cfg(test)]
mod tests {
    use super::untouched;

    #[test]
    fn the_tool_the_cargo_settings_the_justfile_and_the_workflows_need_the_rust_checks() {
        for path in [
            "tools/repo/src/main.rs",
            "tools/other/x",
            ".cargo/config.toml",
            "justfile",
            ".github/workflows/check.yml",
            "docs/conventions/settings.yaml",
        ] {
            assert!(!untouched(&format!("docs/a.md\n{path}\n")), "{path}");
        }
    }

    #[test]
    fn docs_and_code_outside_the_tool_do_not() {
        assert!(untouched("docs/a.md\nsrc/app.ts\nrecords/tasks/x.md\n"));
    }

    #[test]
    fn nothing_changed_runs_every_check() {
        assert!(!untouched(""));
        assert!(!untouched("\n"));
    }
}
