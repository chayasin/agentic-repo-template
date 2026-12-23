use super::shape::{Counts, Forest};
use crate::lists::Ctx;
use crate::lists::milestones::open_line;
use crate::lists::pages::Group;
use crate::lists::tasks::{Task, is_open};
use crate::settings::Milestone;

fn tally(c: Counts) -> String {
    let steps = if c.steps > 0 {
        format!(", steps {}/{}", c.steps_done, c.steps)
    } else {
        String::new()
    };
    format!("{}/{} tasks{steps}", c.done, c.total)
}

fn pending(forest: &Forest, t: &Task) -> bool {
    is_open(t) || forest.counts(t).open() > 0
}

fn goal_lines(ctx: &Ctx, forest: &Forest, root: &Task) -> Vec<String> {
    let mut lines = Vec::new();
    for (depth, t) in forest.walk(root).into_iter().skip(1) {
        let indent = "  ".repeat(depth - 1);
        if forest.is_goal(t) && pending(forest, t) {
            let head = format!(
                "**[{}]({})** {}: {}",
                t.id,
                t.file,
                t.title,
                tally(forest.counts(t))
            );
            lines.push(format!("{indent}- {head}"));
        } else if !forest.is_goal(t) && is_open(t) {
            lines.push(format!("{indent}{}", open_line(ctx, t)));
        }
    }
    if lines.is_empty() {
        lines.push("- Its tasks are all done.".into());
    }
    lines
}

pub fn groups(ctx: &Ctx, all: &[Task], mine: &[&Milestone]) -> Vec<Group> {
    let forest = Forest::new(all);
    let roots: Vec<&Task> = mine.iter().flat_map(|m| forest.roots(&m.id)).collect();
    let loose: Vec<String> = roots
        .iter()
        .filter(|t| !forest.is_goal(t) && is_open(t))
        .map(|t| open_line(ctx, t))
        .collect();
    let mut found = Vec::new();
    if !loose.is_empty() {
        found.push(Group {
            heading: String::new(),
            lines: loose,
        });
    }
    for root in roots
        .iter()
        .filter(|t| forest.is_goal(t) && pending(&forest, t))
    {
        found.push(Group {
            heading: format!(
                "[{}]({}) {}: {}",
                root.id,
                root.file,
                root.title,
                tally(forest.counts(root))
            ),
            lines: goal_lines(ctx, &forest, root),
        });
    }
    found
}

fn overview(forest: &Forest, m: &Milestone, base: &str) -> Vec<String> {
    let roots = forest.roots(&m.id);
    let leaves = forest.leaves(&roots);
    let total = leaves.iter().filter(|t| t.state != "dropped").count();
    let done = leaves.iter().filter(|t| t.state == "done").count();
    let flying = leaves.iter().filter(|t| t.state == "claimed").count();
    let due = m
        .due
        .as_ref()
        .map_or(String::new(), |d| format!(", due {d}"));
    let mut lines = vec![format!(
        "- **{} {}**: {done}/{total} tasks done, {flying} in flight{due}",
        m.id, m.title
    )];
    for root in roots
        .iter()
        .filter(|t| forest.is_goal(t) && pending(forest, t))
    {
        for (depth, t) in forest.walk(root) {
            if forest.is_goal(t) && pending(forest, t) {
                let indent = "  ".repeat(depth + 1);
                let link = format!("[{}]({base}{})", t.id, t.file);
                lines.push(format!(
                    "{indent}- {link} {}: {}",
                    t.title,
                    tally(forest.counts(t))
                ));
            }
        }
    }
    lines
}

pub fn status(ctx: &Ctx, all: &[Task], base: &str) -> String {
    let forest = Forest::new(all);
    let settings = &ctx.repo.settings.tasks.milestones;
    let lines: Vec<String> = settings
        .iter()
        .filter(|m| all.iter().any(|t| t.milestone == m.id))
        .flat_map(|m| overview(&forest, m, base))
        .collect();
    lines.join("\n")
}
