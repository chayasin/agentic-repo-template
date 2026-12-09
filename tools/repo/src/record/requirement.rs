mod file;
mod map;
pub mod met;
mod undo;

use super::header::{self, Fields};
use super::{Written, request, text};
use crate::branch::Ctx;
use crate::ledger::Event;
use regex::Regex;
use std::sync::LazyLock;

pub use file::{find, folder};

pub fn map_path(place: &str) -> Option<String> {
    map::parent_readme(place)
}

static AREA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[a-z0-9][a-z0-9-]*$").expect("re"));

pub struct Said<'a> {
    pub request: &'a str,
    pub words: &'a str,
    pub date: &'a str,
}

fn event(said: &Said, kind: &str) -> Event {
    Event {
        date: said.date.to_owned(),
        request: said.request.to_owned(),
        kind: kind.to_owned(),
        words: said.words.to_owned(),
    }
}

fn cited(ctx: &Ctx, said: &Said) -> Result<(), String> {
    request::locate(ctx, said.request)?;
    if said.words.trim().is_empty() {
        return Err("give the words of the change".into());
    }
    Ok(())
}

pub fn want(ctx: &Ctx, area: &str, said: &Said) -> Result<Written, String> {
    cited(ctx, said)?;
    if !AREA.is_match(area) {
        return Err(format!("the area {area} is not lowercase kebab-case"));
    }
    let slug = text::slug_of(said.words, ctx.settings.filing.max_slug)?;
    let number = file::next_number(ctx);
    let id = format!("RQ-{number}");
    let fields: Fields = vec![
        ("id".into(), header::text(&id)),
        ("title".into(), header::text(said.words.trim())),
        ("state".into(), header::text("wanted")),
        ("area".into(), header::text(area)),
    ];
    let path = format!("{}/{area}/rq-{number}-{slug}.md", folder(ctx));
    let mut found = file::Found {
        path: path.clone(),
        fields,
        now: said.words.trim().to_owned(),
        history: String::new(),
    };
    found.apply(&event(said, "added"), None);
    file::create(ctx, &found)?;
    map::ensure(ctx, &folder(ctx))?;
    Ok(Written {
        path,
        message: format!("{id} wanted"),
        note: format!("; now `just task <milestone> \"<title>\" --for {id}`"),
    })
}

pub fn change(ctx: &Ctx, id: &str, said: &Said) -> Result<Written, String> {
    cited(ctx, said)?;
    let mut found = find(ctx, id)?;
    let kind = if found.state() == "dropped" {
        "restored"
    } else {
        "changed"
    };
    found.apply(&event(said, kind), Some(said.words.trim()));
    file::save(ctx, &found)?;
    let lifted = if kind == "restored" {
        undo::lift(ctx, &found, said)?
    } else {
        String::new()
    };
    Ok(Written {
        path: found.path,
        message: format!("{id} {kind}"),
        note: format!("{lifted}; open a task for what differs"),
    })
}

pub fn drop_it(ctx: &Ctx, id: &str, said: &Said) -> Result<Written, String> {
    cited(ctx, said)?;
    let mut found = find(ctx, id)?;
    if found.state() == "dropped" {
        return Err(format!("{id} is already dropped"));
    }
    let why = format!("Dropped: {}", said.words.trim());
    found.apply(&event(said, "dropped"), Some(&why));
    file::save(ctx, &found)?;
    let note = undo::follow(ctx, &found, said)?;
    Ok(Written {
        path: found.path,
        message: format!("{id} dropped"),
        note,
    })
}
