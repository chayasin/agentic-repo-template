use super::Ctx;
use super::records::{Rec, within};
use crate::filing::task_parts as parts;

#[derive(Clone)]
pub struct Task {
    pub file: String,
    pub id: String,
    pub kind: String,
    pub number: i64,
    pub letter: String,
    pub milestone: String,
    pub state: String,
    pub title: String,
    pub parent: String,
    pub opened: String,
    pub started: String,
    pub steps: i64,
    pub steps_done: i64,
    pub result: Vec<String>,
    pub blocked_by: Vec<String>,
    pub next: i64,
    pub done: String,
}

pub fn task(rec: &Rec, folder: &str) -> Option<Task> {
    let file = rec.rel(folder).to_string();
    let (letter, number) = parts(&file)?;
    Some(Task {
        id: rec.text("id"),
        kind: rec.text("kind"),
        number: i64::try_from(number).unwrap_or(0),
        letter,
        milestone: rec.text("milestone"),
        state: rec.text("state"),
        title: rec.text("title"),
        parent: rec.text("parent"),
        opened: rec.text("opened"),
        started: rec.text("started"),
        steps: rec.number("steps"),
        steps_done: rec.number("steps_done"),
        result: rec.list("result"),
        blocked_by: rec.list("blocked_by"),
        next: rec.number("next"),
        done: rec.text("done"),
        file,
    })
}

pub fn tasks(ctx: &Ctx) -> rusqlite::Result<Vec<Task>> {
    let folder = ctx.place(|p| &p.tasks);
    Ok(within(ctx.repo.db, "task", folder)?
        .iter()
        .filter_map(|r| task(r, folder))
        .collect())
}

pub fn is_open(t: &Task) -> bool {
    ["open", "claimed", "blocked"].contains(&t.state.as_str())
}

pub fn by_number(a: &Task, b: &Task) -> std::cmp::Ordering {
    a.letter.cmp(&b.letter).then(a.number.cmp(&b.number))
}

pub fn mark(t: &Task) -> &'static str {
    match t.state.as_str() {
        "claimed" => "🔨 ",
        "blocked" => "❓ ",
        _ => "",
    }
}

pub fn next_lines(all: &[Task], folder: &str) -> Vec<String> {
    let mut next: Vec<&Task> = all
        .iter()
        .filter(|t| t.next > 0 && is_open(t) && t.state != "blocked")
        .collect();
    next.sort_by_key(|t| t.next);
    next.iter()
        .enumerate()
        .map(|(i, t)| {
            format!(
                "{}. {}[{}]({folder}{}) {}",
                i + 1,
                mark(t),
                t.id,
                t.file,
                t.title
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lists::records::named;

    fn made(file: &str, state: &str, next: &str) -> Task {
        let rec = named(&format!("records/tasks/2026/12/{file}"))
            .with("id", "D-1")
            .with("state", state)
            .with("title", "T")
            .with("next", next);
        task(&rec, "records/tasks").expect("task")
    }

    #[test]
    fn next_lists_open_unblocked_tasks_by_their_place_with_marks() {
        let all = [
            made("d-2-b.md", "claimed", "2"),
            made("d-1-a.md", "open", "1"),
            made("d-3-c.md", "blocked", "3"),
            made("d-4-d.md", "done", "4"),
            made("d-5-e.md", "open", "0"),
        ];
        assert_eq!(
            next_lines(&all, "../"),
            vec![
                "1. [D-1](../2026/12/d-1-a.md) T",
                "2. 🔨 [D-1](../2026/12/d-2-b.md) T"
            ]
        );
    }
}
