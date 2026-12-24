use super::Said;
use super::file::Found;
use crate::branch::Ctx;
use crate::filing;
use crate::ledger::show::commit_of;
use crate::record::header::{self, Fields};
use crate::record::task::{self, Spec};
use crate::record::text;

pub struct Served {
    pub path: String,
    pub fields: Fields,
}

impl Served {
    pub fn id(&self) -> String {
        header::get(&self.fields, "id")
    }

    pub fn state(&self) -> String {
        header::get(&self.fields, "state")
    }

    fn list(&self, key: &str) -> Vec<String> {
        header::strings(&self.fields, key)
    }
}

pub fn served(ctx: &Ctx, rq: &str) -> Result<Vec<Served>, String> {
    let place = task::folder(ctx);
    let mut found = Vec::new();
    for rel in filing::files_under(&ctx.root, &place) {
        let path = format!("{place}/{rel}");
        let fields = header::read(&text::read(&ctx.root, &path)?).fields;
        let one = Served { path, fields };
        if one.list("for").iter().any(|r| r == rq) {
            found.push(one);
        }
    }
    Ok(found)
}

fn commit_line(ctx: &Ctx, id: &str) -> String {
    commit_of(&ctx.root, id).map_or_else(
        || format!("no commit with `Task: {id}` was found; find the change from the task's file"),
        |c| format!("commit {c}"),
    )
}

fn open_states(state: &str) -> bool {
    ["open", "claimed", "blocked"].contains(&state)
}

fn open_undo(ctx: &Ctx, t: &Served, ids: (&str, &str), said: &Said) -> Result<String, String> {
    let (id, tid) = (ids.0.to_owned(), ids.1.to_owned());
    let title = format!("Undo {tid}");
    let body = format!(
        "Revert {tid}, {}, `{}`.\n\n{id} was dropped in {}: {}\n",
        header::get(&t.fields, "title"),
        commit_line(ctx, &tid),
        said.request,
        said.words.trim()
    );
    let spec = Spec {
        kind: &ctx.settings.tasks.default_kind,
        milestone: &header::get(&t.fields, "milestone"),
        title: &title,
        from: &[],
        serves: std::slice::from_ref(&id),
        undoes: std::slice::from_ref(&tid),
        parent: None,
        opened: said.date,
        blocked_by: &[],
        body: Some(&body),
    };
    Ok(format!("opened {} {title}", task::create(ctx, &spec)?.0))
}

pub fn follow(ctx: &Ctx, rq: &Found, said: &Said) -> Result<String, String> {
    let id = rq.id();
    let tasks = served(ctx, &id)?;
    let undone: Vec<String> = tasks
        .iter()
        .filter(|t| t.state() != "dropped")
        .flat_map(|t| t.list("undoes"))
        .collect();
    let mut notes = Vec::new();
    for t in &tasks {
        let (tid, state) = (t.id(), t.state());
        if open_states(&state) && t.list("undoes").is_empty() {
            let why = format!("{id} was dropped ({}): {}", said.request, said.words.trim());
            task::drop_with(ctx, &t.path, &why, said.date)?;
            notes.push(format!("dropped {tid}"));
        } else if state == "done" && t.list("undoes").is_empty() && !undone.contains(&tid) {
            notes.push(open_undo(ctx, t, (&id, &tid), said)?);
        }
    }
    Ok(if notes.is_empty() {
        String::new()
    } else {
        format!("; {}", notes.join(", "))
    })
}

pub fn lift(ctx: &Ctx, rq: &Found, said: &Said) -> Result<String, String> {
    let id = rq.id();
    let mut notes = Vec::new();
    for t in served(ctx, &id)? {
        if open_states(&t.state()) && !t.list("undoes").is_empty() {
            let why = format!(
                "{id} is wanted again ({}): {}",
                said.request,
                said.words.trim()
            );
            task::drop_with(ctx, &t.path, &why, said.date)?;
            notes.push(format!("dropped {}", t.id()));
        }
    }
    Ok(if notes.is_empty() {
        String::new()
    } else {
        format!("; {}", notes.join(", "))
    })
}
