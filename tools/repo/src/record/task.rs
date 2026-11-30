use super::header::{self, Fields};
use super::{Written, flags, requirement, text};
use crate::branch::{Ctx, records};
use crate::filing;
use crate::lists::bare;
use crate::settings::Milestone;

pub fn folder(ctx: &Ctx) -> String {
    bare(&ctx.settings.places.tasks).to_owned()
}

fn next_number(ctx: &Ctx, letter: &str) -> u64 {
    let files = filing::files_under(&ctx.root, &folder(ctx), &filing::TASK);
    let top = files
        .iter()
        .filter_map(|f| filing::task_parts(f))
        .filter(|(l, _)| l == letter)
        .map(|(_, n)| n)
        .max();
    top.unwrap_or(0) + 1
}

pub struct Spec<'a> {
    pub milestone: &'a str,
    pub title: &'a str,
    pub serves: &'a [String],
    pub undoes: &'a [String],
    pub body: Option<&'a str>,
}

fn fields_of(id: &str, found: &Milestone, spec: &Spec) -> Fields {
    let mut fields: Fields = vec![
        ("id".into(), header::text(id)),
        ("milestone".into(), header::text(&found.id)),
        ("state".into(), header::text("open")),
        ("title".into(), header::text(spec.title)),
        ("result".into(), header::text("")),
        ("from".into(), header::list()),
        ("blocked_by".into(), header::list()),
    ];
    for (key, ids) in [("for", spec.serves), ("undoes", spec.undoes)] {
        if !ids.is_empty() {
            fields.push((key.into(), header::texts(ids)));
        }
    }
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
    let slug = text::slug_of(spec.title)?;
    let letter = found.prefix.to_lowercase();
    let next = next_number(ctx, &letter);
    let id = format!("{}-{next}", found.prefix);
    let dir = filing::task_dir(&ctx.settings.filing, &letter, next);
    let path = format!("{}/{dir}/{letter}-{next}-{slug}.md", folder(ctx));
    let fallback = "What it needs, and → where the result goes.\n";
    let words = spec.body.unwrap_or(fallback);
    let body = format!("# {id} — {}\n\n{words}", spec.title);
    let fields = fields_of(&id, found, spec);
    text::create(&ctx.root, &path, &header::with_header(&fields, &body))?;
    Ok((id, path))
}

pub fn add(ctx: &Ctx, milestone: &str, title: &str, flags: &[&str]) -> Result<Written, String> {
    let serves = flags::all(flags, "for");
    for rq in &serves {
        requirement::find(ctx, rq)?;
    }
    let spec = Spec {
        milestone,
        title,
        serves: &serves,
        undoes: &[],
        body: None,
    };
    let (id, path) = create(ctx, &spec)?;
    Ok(Written {
        path,
        message: format!("{id} opened"),
        note: "; write what it needs and where the result goes".into(),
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

pub fn close(ctx: &Ctx, id: &str, result: &str, date: &str) -> Result<Written, String> {
    let task = records::find_task(ctx, id)?;
    if task.state == "done" || task.state == "dropped" {
        return Err(format!("{id} is already {}", task.state));
    }
    if result.trim().is_empty() {
        return Err("give the result in one line".into());
    }
    let path = format!("{}/{}", folder(ctx), task.file);
    let read = header::read(&text::read(&ctx.root, &path)?);
    let mut fields = read.fields;
    let serves = header::strings(&fields, "for");
    header::set(&mut fields, "state", header::text("done"));
    header::remove(&mut fields, "next");
    header::set(&mut fields, "done", header::text(date));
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
        note: String::new(),
    })
}
