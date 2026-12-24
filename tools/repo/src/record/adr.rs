use super::header::{self, Fields};
use super::text;
use crate::branch::{Ctx, git};
use crate::filing::{self, adr};
use crate::lists::bare;

fn chosen<'a>(ctx: &Ctx, topic: Option<&'a str>) -> Result<&'a str, String> {
    let topics = &ctx.settings.adrs.topics;
    let listed: Vec<String> = topics
        .iter()
        .map(|(name, label)| format!("  {name}: {label}"))
        .collect();
    topic.filter(|t| topics.contains_key(*t)).ok_or(format!(
        "an ADR needs a topic, `--topic <topic>`, one of the settings' adrs.topics:\n{}",
        listed.join("\n")
    ))
}

fn path(ctx: &Ctx, word: &str, date: &str, title: &str) -> Result<(u64, String), String> {
    let slug = text::slug_of(title, ctx.settings.filing.max_slug)?;
    let folder = bare(&ctx.settings.places.adrs).to_owned();
    let number = adr::files(&ctx.root, &folder)
        .iter()
        .filter(|f| adr::word(f) == word)
        .filter_map(|f| adr::number(f))
        .max()
        .unwrap_or(0)
        + 1;
    let name = adr::name(word, number, &slug);
    let path = if word == "tadr" {
        format!("{folder}/{}/{name}", adr::TEMPLATE)
    } else {
        filing::path_for(&ctx.root, &ctx.settings.filing, &folder, (date, &name))
    };
    Ok((number, path))
}

fn hidden(ctx: &Ctx) -> bool {
    ctx.settings.adrs.template_commit.is_some()
        && git::text(&ctx.root, &["rev-parse", "--is-shallow-repository"]) == "true"
}

pub fn add(ctx: &Ctx, title: &str, topic: Option<&str>, date: &str) -> Result<String, String> {
    let topic = chosen(ctx, topic)?;
    let template = ctx.settings.adrs.is_template(&ctx.root);
    if !template && hidden(ctx) {
        return Err("a shallow clone hides adrs.templateCommit, so adr or tadr is unknown: git fetch --unshallow".to_owned());
    }
    let word = if template { "tadr" } else { "adr" };
    let (number, path) = path(ctx, word, date, title)?;
    let id = adr::id(word, number);
    let fields: Fields = vec![
        ("id".into(), header::text(&id)),
        ("status".into(), header::text("proposed")),
        ("date".into(), header::text(date)),
        ("topic".into(), header::text(topic)),
        ("summary".into(), header::text(title)),
        ("status_note".into(), header::text("")),
        ("amends".into(), header::list()),
    ];
    let body = format!(
        "# {id} — {title}\n\n- **Status:** proposed · **Date:** {date}\n- **Source:**\n\n## Decision\n\n## Why\n\n## Consequences\n"
    );
    text::create(&ctx.root, &path, &header::with_header(&fields, &body))?;
    Ok(path)
}
