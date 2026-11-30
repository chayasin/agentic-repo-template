use crate::branch::Ctx;
use crate::filing;
use crate::ledger::{self, Event};
use crate::lists::bare;
use crate::record::header::{self, Fields};
use crate::record::text;
use regex::Regex;
use std::sync::LazyLock;

static FILE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^rq-\d+-[a-z0-9-]+\.md$").expect("re"));

pub struct Found {
    pub path: String,
    pub fields: Fields,
    pub now: String,
    pub history: String,
}

impl Found {
    pub fn id(&self) -> String {
        header::get(&self.fields, "id")
    }

    pub fn state(&self) -> String {
        header::get(&self.fields, "state")
    }

    pub fn last_request(&self) -> String {
        let last = ledger::events(&self.history).pop();
        last.map(|e| e.request).unwrap_or_default()
    }

    pub fn apply(&mut self, e: &Event, now: Option<&str>) {
        self.history = format!("{}\n{}", self.history.trim_end(), ledger::line(e));
        let state = ledger::state_after(&e.kind).unwrap_or("wanted");
        header::set(&mut self.fields, "state", header::text(state));
        if let Some(words) = now {
            self.now = words.to_owned();
        }
    }

    fn render(&self) -> String {
        let heading = format!("# {} — {}", self.id(), header::get(&self.fields, "title"));
        let body = format!(
            "{heading}\n\n## Now\n{}\n\n## History\n{}\n",
            self.now.trim(),
            self.history.trim()
        );
        header::with_header(&self.fields, &body)
    }
}

pub fn folder(ctx: &Ctx) -> String {
    bare(&ctx.settings.places.requirements).to_owned()
}

pub fn files(ctx: &Ctx) -> Vec<String> {
    filing::files_under(&ctx.root, &folder(ctx), &FILE)
}

pub fn next_number(ctx: &Ctx) -> u64 {
    let top = files(ctx).iter().filter_map(|f| ledger::number_of(f)).max();
    top.unwrap_or(0) + 1
}

fn parse(path: &str, source: &str) -> Result<Found, String> {
    let read = header::read(source);
    let broken = || format!("{path} has no ## Now and ## History");
    let (_, rest) = read.body.split_once("## Now\n").ok_or_else(broken)?;
    let (now, history) = rest.split_once("\n## History\n").ok_or_else(broken)?;
    Ok(Found {
        path: path.to_owned(),
        fields: read.fields,
        now: now.trim().to_owned(),
        history: history.trim().to_owned(),
    })
}

pub fn find(ctx: &Ctx, id: &str) -> Result<Found, String> {
    let number = id.strip_prefix("RQ-").and_then(|n| n.parse::<u64>().ok());
    let file = files(ctx)
        .into_iter()
        .find(|f| number.is_some() && ledger::number_of(f) == number);
    let rel = file.ok_or_else(|| format!("no requirement {id}"))?;
    let path = format!("{}/{rel}", folder(ctx));
    parse(&path, &text::read(&ctx.root, &path)?)
}

pub fn save(ctx: &Ctx, found: &Found) -> Result<(), String> {
    text::replace(&ctx.root, &found.path, &found.render())
}

pub fn create(ctx: &Ctx, found: &Found) -> Result<(), String> {
    text::create(&ctx.root, &found.path, &found.render())
}
