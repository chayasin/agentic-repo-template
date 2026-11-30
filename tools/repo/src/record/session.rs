use super::header::{self, Fields};
use super::{Written, text};
use crate::branch::Ctx;
use crate::fields::now_of;
use crate::lists::bare;
use crate::tree::links::{Rewrite, rewrite_links};
use regex::Regex;
use serde_yaml_ng::Value;
use std::sync::LazyLock;

static YEAR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\d{4}$").expect("re"));
static MONTH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\d{2}$").expect("re"));
static FILE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\d{4}-\d{2}-\d{2}-\d+-.+\.md$").expect("re"));
static SLUG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[a-z0-9]+(-[a-z0-9]+)*$").expect("re"));

const FIRST_NOW: &str = "Filling in the template: D-1.";

pub struct Seen {
    pub path: String,
    pub date: String,
    pub order: i64,
    now: String,
}

fn months(ctx: &Ctx, folder: &str) -> Result<Vec<String>, String> {
    let mut found = Vec::new();
    for year in text::names(&ctx.root.join(folder), &YEAR)? {
        let dir = format!("{folder}/{year}");
        for month in text::names(&ctx.root.join(&dir), &MONTH)? {
            found.push(format!("{dir}/{month}"));
        }
    }
    Ok(found)
}

fn seen(ctx: &Ctx, folder: &str) -> Result<Vec<Seen>, String> {
    let mut all = Vec::new();
    for dir in months(ctx, folder)? {
        for file in text::names(&ctx.root.join(&dir), &FILE)? {
            let path = format!("{dir}/{file}");
            let read = header::read(&text::read(&ctx.root, &path)?);
            all.push(Seen {
                date: header::get(&read.fields, "date"),
                order: header::get(&read.fields, "order").parse().unwrap_or(0),
                now: now_of(&read.body),
                path,
            });
        }
    }
    Ok(all)
}

pub fn latest(ctx: &Ctx) -> Result<Option<Seen>, String> {
    let folder = bare(&ctx.settings.places.sessions).to_owned();
    let all = seen(ctx, &folder)?;
    Ok(all
        .into_iter()
        .max_by(|a, b| (&a.date, a.order).cmp(&(&b.date, b.order))))
}

pub fn add(ctx: &Ctx, slug: &str, title: &str, date: &str) -> Result<Written, String> {
    if !SLUG.is_match(slug) {
        return Err("the slug is lowercase a-z, 0-9 and hyphens, such as sixth-session".into());
    }
    let month = &date[..7];
    let folder = bare(&ctx.settings.places.sessions).to_owned();
    let all = seen(ctx, &folder)?;
    let before = all
        .iter()
        .max_by(|a, b| (&a.date, a.order).cmp(&(&b.date, b.order)));
    let dir = format!("{folder}/{}/{}", &date[..4], &date[5..7]);
    let order = all.iter().filter(|s| s.date == date).count() + 1;
    let path = format!("{dir}/{date}-{order}-{slug}.md");
    std::fs::create_dir_all(ctx.root.join(&dir)).map_err(|e| format!("{dir}: {e}"))?;
    let now = before.map_or_else(|| FIRST_NOW.to_owned(), |b| carried(b, &path));
    let body = format!(
        "# {date} — {title}\n\n*Part of [Log — {month}](README.md).*\n\n1. \n\n## Now\n\n{now}\n"
    );
    let fields: Fields = vec![
        ("date".into(), header::text(date)),
        ("order".into(), Value::from(order)),
        ("title".into(), header::text(title)),
    ];
    text::create(&ctx.root, &path, &header::with_header(&fields, &body))?;
    Ok(Written {
        message: format!("session {date}-{order}-{slug} opened"),
        path,
        note: if before.is_some() {
            "; its Now is the last session's, to bring up to date"
        } else {
            "; its Now is a placeholder, to write"
        }
        .into(),
    })
}

fn carried(before: &Seen, to: &str) -> String {
    let same = |p: &str, a: &str| (p.to_owned(), a.to_owned());
    let job = Rewrite {
        from: &before.path,
        to,
        remap: &same,
        rename_text: false,
    };
    rewrite_links(&before.now, &job)
}
