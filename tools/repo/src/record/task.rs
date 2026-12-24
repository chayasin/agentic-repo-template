use super::header::{self, Fields};
use super::opened::{self, Given};
use super::taskid::{known_kind, next_number};
use super::{Written, flags, goals, requirement, result, text};
use crate::branch::{Ctx, records};
use crate::filing;
use crate::lists::bare;
use crate::settings::Milestone;

pub fn folder(ctx: &Ctx) -> String {
    bare(&ctx.settings.places.tasks).to_owned()
}

pub struct Spec<'a> {
    pub kind: &'a str,
    pub milestone: &'a str,
    pub title: &'a str,
    pub serves: &'a [String],
    pub from: &'a [String],
    pub undoes: &'a [String],
    pub parent: Option<&'a str>,
    pub opened: &'a str,
    pub blocked_by: &'a [String],
    pub body: Option<&'a str>,
}

fn fields_of(id: &str, found: &Milestone, spec: &Spec) -> Fields {
    let mut fields: Fields = vec![
        ("id".into(), header::text(id)),
        ("kind".into(), header::text(spec.kind)),
        ("milestone".into(), header::text(&found.id)),
        ("state".into(), header::text("open")),
        ("title".into(), header::text(spec.title)),
        ("result".into(), header::text("")),
        ("from".into(), header::texts(spec.from)),
        ("blocked_by".into(), header::texts(spec.blocked_by)),
    ];
    if let Some(parent) = spec.parent {
        fields.push(("parent".into(), header::text(parent)));
    }
    for (key, ids) in [("for", spec.serves), ("undoes", spec.undoes)] {
        if !ids.is_empty() {
            fields.push((key.into(), header::texts(ids)));
        }
    }
    fields.push(("opened".into(), header::text(spec.opened)));
    fields
}

pub fn create(ctx: &Ctx, spec: &Spec) -> Result<(String, String), String> {
    let all = &ctx.settings.tasks.milestones;
    let Some(found) = all.iter().find(|m| m.id == spec.milestone) else {
        let names: Vec<&str> = all.iter().map(|m| m.id.as_str()).collect();
        return Err(format!(
            "no milestone {}; the settings name {}",
            spec.milestone,
            names.join(", ")
        ));
    };
    known_kind(ctx, spec.kind)?;
    let slug = text::slug_of(spec.title, ctx.settings.filing.max_slug)?;
    let next = next_number(ctx);
    let id = format!("{}-{next}", spec.kind);
    let name = format!("{id}-{slug}.md");
    let filing = &ctx.settings.filing;
    let path = filing::path_for(&ctx.root, filing, &folder(ctx), (spec.opened, &name));
    let fallback = "What it needs, and → where the result goes.\n";
    let words = spec.body.unwrap_or(fallback);
    let kind = crate::workkinds::find(&ctx.root, &ctx.settings, spec.kind)?;
    let body = kind.with_sections(&format!("# {id} — {}\n\n{words}", spec.title));
    let fields = fields_of(&id, found, spec);
    text::create(&ctx.root, &path, &header::with_header(&fields, &body))?;
    Ok((id, path))
}

pub fn add(ctx: &Ctx, args: &[&str], given: &Given) -> Result<Written, String> {
    let (milestone, title, flags) = (args[0], args[1], &args[2..]);
    opened::check(flags)?;
    let serves = flags::all(flags, "for");
    for rq in &serves {
        requirement::find(ctx, rq)?;
    }
    let from = opened::led_by(ctx, flags)?;
    let kind = flags::one(flags, "kind").unwrap_or_else(|| ctx.settings.tasks.default_kind.clone());
    let parent = flags::one(flags, "parent");
    if let Some(goal) = &parent {
        goals::new_child(ctx, goal)?;
    }
    let blockers = flags::all(flags, "blocked-by");
    for id in &blockers {
        records::find_task(ctx, id)?;
    }
    let brief = given.brief();
    let spec = Spec {
        kind: &kind,
        milestone,
        title,
        serves: &serves,
        from: &from,
        undoes: &[],
        parent: parent.as_deref(),
        opened: given.date,
        blocked_by: &blockers,
        body: brief.as_deref(),
    };
    let (id, path) = create(ctx, &spec)?;
    if let Some(goal) = &parent {
        goals::make_goal(ctx, goal)?;
    }
    let also = opened::then(ctx, &id, flags, given)?;
    Ok(Written {
        path,
        message: format!("{id} opened{also}"),
        note: opened::note(brief.is_some(), also),
    })
}

pub fn drop_with(ctx: &Ctx, path: &str, why: &str, date: &str) -> Result<(), String> {
    let read = header::read(&text::read(&ctx.root, path)?);
    let mut fields = read.fields;
    header::set(&mut fields, "state", header::text("dropped"));
    header::remove(&mut fields, "next");
    header::set(&mut fields, "done", header::text(date));
    let body = format!("{}\n\nDropped {date}: {why}\n", read.body.trim_end());
    text::replace(&ctx.root, path, &header::with_header(&fields, &body))
}

fn add_paths(fields: &mut Fields, found: Vec<String>) {
    let mut kept = header::strings(fields, "result");
    let single = header::get(fields, "result");
    if !single.is_empty() {
        kept.push(single);
    }
    for path in found {
        if !kept.contains(&path) {
            kept.push(path);
        }
    }
    if !kept.is_empty() {
        header::set(fields, "result", header::texts(&kept));
    }
}

pub fn refuse_open_children(ctx: &Ctx, id: &str) -> Result<(), String> {
    let open = records::open_children(ctx, id);
    if open.is_empty() {
        return Ok(());
    }
    let ids: Vec<&str> = open.iter().map(|t| t.id.as_str()).collect();
    Err(format!(
        "{id} is a goal with open tasks: {}",
        ids.join(", ")
    ))
}

pub fn close(ctx: &Ctx, id: &str, result: &str, date: &str) -> Result<Written, String> {
    let task = records::find_task(ctx, id)?;
    if task.state == "done" || task.state == "dropped" {
        return Err(format!("{id} is already {}", task.state));
    }
    if result.trim().is_empty() {
        return Err("give the result in one line".into());
    }
    refuse_open_children(ctx, id)?;
    let path = format!("{}/{}", folder(ctx), task.file);
    let read = header::read(&text::read(&ctx.root, &path)?);
    let mut fields = read.fields;
    let serves = header::strings(&fields, "for");
    header::set(&mut fields, "state", header::text("done"));
    header::remove(&mut fields, "next");
    header::set(&mut fields, "done", header::text(date));
    if header::get(&fields, "started").is_empty() {
        header::set(&mut fields, "started", header::text(date));
    }
    let (there, dropped) = result::recorded_paths(ctx, result);
    add_paths(&mut fields, there);
    let body = format!(
        "{}\n\nDone {date}: {}\n",
        read.body.trim_end(),
        result.trim()
    );
    text::replace(&ctx.root, &path, &header::with_header(&fields, &body))?;
    requirement::met::after(ctx, &serves, (id, date))?;
    Ok(Written {
        path,
        message: format!("{id} done"),
        note: if dropped.is_empty() {
            String::new()
        } else {
            format!("; not recorded in result: {}", dropped.join(", "))
        },
    })
}
