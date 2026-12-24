use crate::branch::Ctx;
use crate::branch::records::{Task, tasks};

pub const MOST_ABOVE: usize = 3;

fn parent_of<'a>(all: &'a [Task], id: &str) -> Option<&'a str> {
    let found = all.iter().find(|t| t.id == id)?;
    Some(found.parent.as_str()).filter(|p| !p.is_empty())
}

pub struct Climb<'a> {
    pub chain: Vec<&'a str>,
    pub cyclic: bool,
}

pub fn climb<'a>(id: &str, parent_of: impl Fn(&str) -> Option<&'a str>) -> Climb<'a> {
    let mut chain: Vec<&str> = Vec::new();
    let mut at = id;
    while let Some(parent) = parent_of(at) {
        if parent == id || chain.contains(&parent) {
            return Climb {
                chain,
                cyclic: true,
            };
        }
        chain.push(parent);
        at = parent;
    }
    Climb {
        chain,
        cyclic: false,
    }
}

pub fn above(all: &[Task], id: &str) -> Vec<String> {
    let found = climb(id, |at| parent_of(all, at));
    found.chain.into_iter().map(str::to_owned).collect()
}

fn height(all: &[Task], id: &str, left: usize) -> usize {
    if left == 0 || id.is_empty() {
        return 0;
    }
    let below = all.iter().filter(|t| t.parent == id && t.id != id);
    below
        .map(|t| 1 + height(all, &t.id, left - 1))
        .max()
        .unwrap_or(0)
}

pub fn placeable(all: &[Task], id: &str, parent: &str) -> Result<(), String> {
    if id == parent {
        return Err(format!("{id} cannot be its own goal"));
    }
    let Some(goal) = all.iter().find(|t| t.id == parent) else {
        return Err(format!("no task {parent} to be the goal"));
    };
    if goal.kind == "retro" {
        return Err(format!(
            "{parent} is a retro task; a retro never becomes a goal"
        ));
    }
    let chain = above(all, parent);
    if chain.iter().any(|c| c == id) {
        return Err(format!("{parent} sits under {id}; that would make a cycle"));
    }
    let deepest = chain.len() + 1 + height(all, id, MOST_ABOVE + 1);
    if deepest > MOST_ABOVE {
        return Err(format!(
            "goals nest at most {MOST_ABOVE} deep; {id} under {parent} would make a task with {deepest} goals above it"
        ));
    }
    Ok(())
}

pub fn make_goal(ctx: &Ctx, goal: &str) -> Result<(), String> {
    let found = crate::branch::records::find_task(ctx, goal)?;
    let path = format!("{}/{}", super::task::folder(ctx), found.file);
    let read = super::header::read(&super::text::read(&ctx.root, &path)?);
    if super::header::get(&read.fields, "kind") == "goal" {
        return Ok(());
    }
    let mut fields = read.fields;
    super::header::set(&mut fields, "kind", super::header::text("goal"));
    let text = super::header::with_header(&fields, &read.body);
    super::text::replace(&ctx.root, &path, &text)
}

pub fn new_child(ctx: &Ctx, parent: &str) -> Result<(), String> {
    let all = tasks(ctx);
    placeable(&all, "", parent)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all(pairs: &[(&str, &str)]) -> Vec<Task> {
        pairs
            .iter()
            .map(|(id, parent)| Task {
                file: format!("{id}.md"),
                id: (*id).into(),
                kind: String::new(),
                alias: String::new(),
                state: "open".into(),
                title: "T".into(),
                parent: (*parent).into(),
            })
            .collect()
    }

    #[test]
    fn a_chain_lists_the_goals_above_nearest_first_and_stops_at_a_cycle() {
        let tree = all(&[("D-1", ""), ("D-2", "D-1"), ("D-3", "D-2")]);
        assert_eq!(above(&tree, "D-3"), ["D-2", "D-1"]);
        let loop_ = all(&[("D-1", "D-2"), ("D-2", "D-1")]);
        assert_eq!(above(&loop_, "D-1"), ["D-2"]);
    }

    #[test]
    fn a_goal_may_not_be_itself_missing_a_descendant_or_too_deep() {
        let tree = all(&[
            ("D-1", ""),
            ("D-2", "D-1"),
            ("D-3", "D-2"),
            ("D-4", "D-3"),
            ("D-5", ""),
        ]);
        assert!(
            placeable(&tree, "D-1", "D-1")
                .unwrap_err()
                .contains("own goal")
        );
        assert!(
            placeable(&tree, "D-5", "D-9")
                .unwrap_err()
                .contains("no task D-9")
        );
        assert!(
            placeable(&tree, "D-1", "D-3")
                .unwrap_err()
                .contains("cycle")
        );
        assert!(
            placeable(&tree, "D-5", "D-4")
                .unwrap_err()
                .contains("at most 3")
        );
        assert!(placeable(&tree, "D-5", "D-3").is_ok());
        assert!(
            placeable(&tree, "D-1", "D-5")
                .unwrap_err()
                .contains("at most 3")
        );
    }
}
