use super::header::{self, Fields};
use super::{Written, text};
use crate::branch::Ctx;
use crate::filing;
use crate::lists::bare;
use serde_yaml_ng::Value;

pub struct Given<'a> {
    pub id: &'a str,
    pub request: &'a str,
    pub answer: &'a str,
    pub went_to: &'a str,
    pub date: &'a str,
}

struct Known {
    file: String,
    number: u64,
    id: String,
    state: String,
}

fn folder(ctx: &Ctx) -> String {
    bare(&ctx.settings.places.questions).to_owned()
}

fn known(ctx: &Ctx) -> Result<Vec<Known>, String> {
    let dir = folder(ctx);
    let files = filing::files_under(&ctx.root, &dir);
    files
        .into_iter()
        .map(|file| {
            let read = header::read(&text::read(&ctx.root, &format!("{dir}/{file}"))?);
            Ok(Known {
                number: filing::number(&file).unwrap_or(0),
                id: header::get(&read.fields, "id"),
                state: header::get(&read.fields, "state"),
                file,
            })
        })
        .collect()
}

pub fn check_body(body: &str) -> Result<(), String> {
    let mut sections: Vec<(String, bool)> = Vec::new();
    let mut fence = false;
    for line in body.lines() {
        if line.trim_start().starts_with("```") {
            fence = !fence;
        } else if !fence && let Some(name) = line.strip_prefix("## ") {
            sections.push((name.trim().to_owned(), false));
        } else if !line.trim().is_empty()
            && let Some(last) = sections.last_mut()
        {
            last.1 = true;
        }
    }
    let missing: Vec<&str> = ["Now", "Recommendation"]
        .into_iter()
        .filter(|want| !sections.iter().any(|(name, full)| name == want && *full))
        .collect();
    if missing.is_empty() {
        return Ok(());
    }
    Err(format!(
        "the body lacks a filled ## {}; {}",
        missing.join(" and ## "),
        super::stdin::ASK_USAGE
    ))
}

pub fn add(ctx: &Ctx, title: &str, body: &str, date: &str) -> Result<Written, String> {
    let slug = text::slug_of(title, ctx.settings.filing.max_slug)?;
    let next = known(ctx)?.iter().map(|q| q.number).max().unwrap_or(0) + 1;
    let id = format!("question-{next}");
    let name = format!("{id}-{slug}.md");
    let path = filing::path_for(&ctx.root, &ctx.settings.filing, &folder(ctx), (date, &name));
    let fields: Fields = vec![
        ("id".into(), header::text(&id)),
        ("title".into(), header::text(title)),
        ("state".into(), header::text("open")),
        ("asked".into(), header::text(date)),
    ];
    let body = format!("# {id} — {title}\n\n{}\n", body.trim());
    text::create(&ctx.root, &path, &header::with_header(&fields, &body))?;
    Ok(Written {
        path,
        message: format!("{id} asked"),
        note: String::new(),
    })
}

fn find_one<'a>(ctx: &Ctx, all: &'a [Known], id: &str) -> Result<&'a Known, String> {
    let ids = crate::ids::Ids::new(&ctx.settings, &ctx.root);
    let at = ids.pick(id, all, |q| (q.id.as_str(), ""))?;
    at.map(|i| &all[i])
        .ok_or_else(|| format!("no question {id}"))
}

pub fn stored_id(ctx: &Ctx, id: &str) -> Result<String, String> {
    let all = known(ctx)?;
    Ok(find_one(ctx, &all, id).map_or_else(|_| id.to_owned(), |q| q.id.clone()))
}

fn open_one(ctx: &Ctx, id: &str, request: &str) -> Result<String, String> {
    let all = known(ctx)?;
    let question = find_one(ctx, &all, id)?;
    if question.state != "open" {
        return Err(format!("{id} is not open; it is {}", question.state));
    }
    super::request::locate(ctx, request)?;
    Ok(format!("{}/{}", folder(ctx), question.file))
}

pub fn answer(ctx: &Ctx, given: &Given) -> Result<Written, String> {
    let request = given.request;
    let path = open_one(ctx, given.id, request)?;
    let (target, heading) = super::request::locate(ctx, request)?;
    let read = header::read(&text::read(&ctx.root, &path)?);
    let from = path.rsplit_once('/').map_or("", |(d, _)| d);
    let link = text::relative(from, &target);
    let anchor = crate::check::links::slug(&heading);
    let added = format!(
        "\n## Answer\n\n{} ([{request}]({link}#{anchor}))\n\n## Went to\n\n{}\n",
        given.answer, given.went_to
    );
    let mut fields = read.fields;
    header::set(&mut fields, "state", header::text("answered"));
    header::set(
        &mut fields,
        "answered",
        Value::String(given.date.to_owned()),
    );
    let body = format!("{}\n{added}", read.body.trim_end());
    text::replace(&ctx.root, &path, &header::with_header(&fields, &body))?;
    Ok(Written {
        path,
        message: format!("{} answered", given.id),
        note: String::new(),
    })
}
