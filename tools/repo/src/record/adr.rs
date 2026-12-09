use super::header::{self, Fields};
use super::text;
use crate::branch::Ctx;
use crate::lists::bare;
use regex::Regex;
use std::sync::LazyLock;

static FILE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\d{4}-.+\.md$").expect("re"));

pub fn add(ctx: &Ctx, title: &str, date: &str) -> Result<String, String> {
    let slug = text::slug_of(title, ctx.settings.filing.max_slug)?;
    let folder = bare(&ctx.settings.places.adrs).to_owned();
    let files = text::names(&ctx.root.join(&folder), &FILE)?;
    let last: u64 = files.last().map_or(0, |f| f[..4].parse().unwrap_or(0));
    let next = format!("{:04}", last + 1);
    let path = format!("{folder}/{next}-{slug}.md");
    let fields: Fields = vec![
        ("id".into(), header::text(&format!("ADR-{next}"))),
        ("status".into(), header::text("proposed")),
        ("date".into(), header::text(date)),
        ("summary".into(), header::text(title)),
        ("status_note".into(), header::text("")),
        ("amends".into(), header::list()),
    ];
    let body = format!(
        "# ADR-{next} — {title}\n\n- **Status:** proposed · **Date:** {date}\n- **Source:**\n\n## Context\n\n## Decision\n\n## Consequences\n"
    );
    text::create(&ctx.root, &path, &header::with_header(&fields, &body))?;
    Ok(path)
}
