use super::Ctx;
use super::tasks::{Task, by_number, tasks};
use crate::check::Repo;
use std::path::Path;

pub fn ready(all: &[Task], max_builders: usize, wanted: Option<usize>) -> Vec<&Task> {
    let claimed = all.iter().filter(|t| t.state == "claimed").count();
    let limit = wanted.unwrap_or_else(|| max_builders.saturating_sub(claimed));
    let cleared = |id: &String| {
        all.iter()
            .any(|t| &t.id == id && matches!(t.state.as_str(), "done" | "dropped"))
    };
    let mut found: Vec<&Task> = all
        .iter()
        .filter(|t| t.state == "open" && t.blocked_by.iter().all(cleared))
        .collect();
    found.sort_by(|a, b| {
        let place = |t: &Task| if t.next > 0 { t.next } else { i64::MAX };
        place(a).cmp(&place(b)).then_with(|| by_number(a, b))
    });
    found.truncate(limit);
    found
}

pub fn command(session: &crate::Session, args: &[String]) -> Result<bool, String> {
    let wanted = match args.first() {
        Some(n) => Some(
            n.parse::<usize>()
                .map_err(|_| format!("not a number: {n}"))?,
        ),
        None => None,
    };
    let root = Path::new(".");
    let repo = Repo::new(&session.db, &session.settings, &session.tree, root);
    let ctx = Ctx { repo: &repo, root };
    let all = tasks(&ctx).map_err(|e| e.to_string())?;
    let folder = ctx.place(|p| &p.tasks);
    let max = session.settings.tasks.max_builders;
    for t in ready(&all, max, wanted) {
        let step = first_step(root, &session.settings, t);
        println!("{}  {}  {folder}/{}{step}", t.id, t.title, t.file);
    }
    Ok(true)
}

fn first_step(root: &Path, settings: &crate::settings::Settings, task: &Task) -> String {
    let kind = crate::workkinds::of_task(settings, &task.kind, &task.id);
    match crate::workkinds::find(root, settings, &kind) {
        Ok(found) => found
            .steps
            .first()
            .map(|s| format!("  next: {}, {}", s.role, s.gate))
            .unwrap_or_default(),
        Err(why) => format!("  next: unknown, {why}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lists::records::named;
    use crate::lists::tasks::task;

    fn made(id: &str, state: &str, next: &str, blocked: &[&str]) -> Task {
        let file = format!("{}-x.md", id.to_lowercase());
        let rec = named(&format!("records/tasks/2026/12/{file}"))
            .with("id", id)
            .with("state", state)
            .with("title", "T")
            .with("next", next)
            .with_list("blocked_by", blocked);
        task(&rec, "records/tasks").expect("task")
    }

    fn ids(found: &[&Task]) -> Vec<String> {
        found.iter().map(|t| t.id.clone()).collect()
    }

    #[test]
    fn ready_skips_blocked_by_open_tasks_and_orders_by_next_then_id() {
        let all = [
            made("D-1", "open", "0", &[]),
            made("D-2", "open", "2", &[]),
            made("D-3", "open", "1", &[]),
            made("D-4", "open", "0", &["D-1"]),
            made("D-5", "open", "0", &["D-9"]),
            made("D-6", "open", "0", &["owner"]),
            made("D-7", "open", "0", &["D-77"]),
            made("D-9", "done", "0", &[]),
        ];
        assert_eq!(ids(&ready(&all, 9, None)), ["D-3", "D-2", "D-1", "D-5"]);
    }

    #[test]
    fn the_free_builders_cap_the_list_unless_a_number_is_given() {
        let all = [
            made("D-1", "claimed", "0", &[]),
            made("D-2", "open", "0", &[]),
            made("D-3", "open", "0", &[]),
            made("D-4", "open", "0", &[]),
        ];
        assert_eq!(ids(&ready(&all, 3, None)), ["D-2", "D-3"]);
        assert_eq!(ids(&ready(&all, 3, Some(3))), ["D-2", "D-3", "D-4"]);
        assert!(ready(&all, 1, None).is_empty());
    }
}
