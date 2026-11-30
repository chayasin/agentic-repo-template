use super::Ctx;
use super::milestones::with_intro;
use super::tasks::{Task, is_open, next_lines};
use crate::settings::Milestone;

fn board_row(all: &[Task], m: &Milestone) -> String {
    let count = |state: &str| {
        all.iter()
            .filter(|t| t.milestone == m.id && t.state == state)
            .count()
    };
    let counts: Vec<String> = ["open", "claimed", "blocked", "done"]
        .iter()
        .map(|s| count(s).to_string())
        .collect();
    format!(
        "| [{0}]({0}) | {1} {2} | {3} |",
        m.list,
        m.id,
        m.title,
        counts.join(" | ")
    )
}

pub fn board(ctx: &Ctx, all: &[Task]) -> String {
    let rows: Vec<String> = ctx
        .repo
        .settings
        .tasks
        .milestones
        .iter()
        .map(|m| board_row(all, m))
        .collect();
    let next = next_lines(all, "").join("\n");
    let next = if next.is_empty() {
        "Nothing named next.".into()
    } else {
        next
    };
    let table = format!(
        "| List | Milestone | Open | Claimed | Blocked | Done |\n|---|---|---|---|---|---|\n{}",
        rows.join("\n")
    );
    let mut files = Vec::new();
    if all.iter().any(|t| !is_open(t) && t.done.len() == 10) {
        files.push("- [Done, by day](done/README.md)".to_owned());
    }
    files.extend(Some(super::ranges::letters(all)).filter(|l| !l.is_empty()));
    let files = if files.is_empty() {
        String::new()
    } else {
        format!("\n\n## The files\n\n{}", files.join("\n"))
    };
    with_intro(
        ctx,
        "README.md",
        &format!("{table}\n\n## Next, in order\n\n{next}{files}"),
    )
}
