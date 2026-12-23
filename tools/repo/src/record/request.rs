use super::header::{self, Fields};
use super::{fallback, flush, inbox, notice, session, stdin, text};
use crate::branch::Ctx;
use crate::filing;
use crate::lists::bare;
use crate::messages;
use regex::Regex;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::LazyLock;

static FILE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\d{4}-\d{2}-\d{2}-\d+-.+\.md$").expect("re"));

pub struct Target {
    text: String,
    count: u64,
    dirty: bool,
}

impl Target {
    pub fn push(&mut self, id: &str, line: &super::flush::Line) {
        let (time, by, words) = (&line.at[11..16], line.by, &line.prompt);
        if self.count > 0 {
            self.text.push('\n');
        }
        self.text.push_str(&messages::section(id, time, by, words));
        self.count += 1;
        self.dirty = true;
    }
}

pub fn id_of(date: &str, k: u64) -> String {
    format!("msg-{}-{k}", date.replace('-', ""))
}

fn name_for(ctx: &Ctx, date: &str) -> Result<String, String> {
    let latest = session::latest(ctx)?;
    let named = latest.filter(|s| s.date == date).map(|s| s.path);
    Ok(named.map_or(format!("{date}-0-day.md"), |p| {
        p.rsplit('/').next().unwrap_or(&p).to_owned()
    }))
}

fn fresh(name: &str, date: &str) -> Target {
    let order: i64 = name[11..]
        .split('-')
        .next()
        .unwrap_or("0")
        .parse()
        .unwrap_or(0);
    let fields: Fields = vec![
        ("date".into(), header::text(date)),
        ("order".into(), serde_yaml_ng::Value::from(order)),
        ("messages".into(), serde_yaml_ng::Value::from(0)),
    ];
    Target {
        text: header::with_header(&fields, ""),
        count: 0,
        dirty: true,
    }
}

fn load_day(
    ctx: &Ctx,
    files: &mut BTreeMap<String, Target>,
    dir: &str,
    date: &str,
) -> Result<(), String> {
    for file in text::names(&ctx.root.join(dir), &FILE).unwrap_or_default() {
        let path = format!("{dir}/{file}");
        if !file.starts_with(date) || files.contains_key(&path) {
            continue;
        }
        let body = text::read(&ctx.root, &path)?;
        let count = messages::counter(&body)
            .ok_or(format!("{path} has no messages counter in its header"))?;
        files.insert(
            path,
            Target {
                text: body,
                count,
                dirty: false,
            },
        );
    }
    Ok(())
}

pub fn place(
    ctx: &Ctx,
    files: &mut BTreeMap<String, Target>,
    folder: &str,
    date: &str,
) -> Result<(String, String), String> {
    let dir = filing::dated_dir(&ctx.root, &ctx.settings.filing, folder, date);
    let month = format!("{folder}/{}/{}", &date[..4], &date[5..7]);
    for each in [&month, &dir] {
        load_day(ctx, files, each, date)?;
    }
    let name = name_for(ctx, date)?;
    let path = files
        .keys()
        .find(|p| filing::base(p) == name)
        .map_or_else(|| format!("{dir}/{name}"), Clone::clone);
    files
        .entry(path.clone())
        .or_insert_with(|| fresh(&name, date));
    let before: u64 = files
        .iter()
        .filter(|(p, _)| p.rsplit('/').next().is_some_and(|n| n.starts_with(date)))
        .map(|(_, t)| t.count)
        .sum();
    Ok((id_of(date, before + 1), path))
}

pub fn write_all(ctx: &Ctx, files: &BTreeMap<String, Target>) -> Result<(), String> {
    for (path, target) in files.iter().filter(|(_, t)| t.dirty) {
        let full = ctx.root.join(path);
        std::fs::create_dir_all(full.parent().ok_or("no folder")?)
            .map_err(|e| format!("{path}: {e}"))?;
        text::replace(
            &ctx.root,
            path,
            &messages::with_counter(&target.text, target.count),
        )?;
    }
    Ok(())
}

pub fn locate(ctx: &Ctx, id: &str) -> Result<(String, String), String> {
    let wrong = || format!("no owner's message {id}; give its ID, such as msg-20261130-4");
    let want = messages::split(id).ok_or_else(wrong)?;
    let stamp = want.0;
    let dir = format!(
        "{}/{}/{}",
        bare(&ctx.settings.places.requests),
        &stamp[..4],
        &stamp[4..6]
    );
    for file in filing::files_where(&ctx.root, &dir, &FILE) {
        let body = text::read(&ctx.root, &format!("{dir}/{file}"))?;
        if let Some(h) = messages::headings(&body)
            .into_iter()
            .find(|h| messages::split(&h.id) == Some(want))
        {
            let written = body.lines().nth(h.line).unwrap_or_default();
            let heading = written.trim_start_matches("## ").to_owned();
            return Ok((format!("{dir}/{file}"), heading));
        }
    }
    Err(wrong())
}

pub(super) fn home_of(dir: &Path) -> Option<std::path::PathBuf> {
    dir.to_string_lossy()
        .strip_suffix("/.git")
        .map(std::path::PathBuf::from)
}

pub fn command(args: &[&str], here: &Path) -> Result<String, String> {
    if args.contains(&"--flush") {
        flush::run(here)?;
        fallback::run(here)?;
        return Ok(notice::notice(here).unwrap_or_default());
    }
    let words = stdin::quote()?;
    let dir = inbox::common_dir(here).ok_or("not in a git repository")?;
    let ctx = home_of(&dir).and_then(|home| Ctx::open(&home).ok());
    if let Some(ctx) = ctx.filter(|_| !args.contains(&"--again")) {
        super::repeat::refuse(&ctx, &dir, &words)?;
    }
    let line = inbox::line("request", &text::now_utc(), &words, "hand");
    inbox::store(&dir, &line).map_err(|e| format!("inbox: {e}"))?;
    match flush::run(here)? {
        Some(done) => Ok(format!("wrote {}", done.last_path)),
        None => Err("the message is in the inbox but nothing was filed".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_the_day_and_a_counter() {
        assert_eq!(id_of("2026-11-30", 4), "msg-20261130-4");
    }
}
