use super::Ctx;
use super::text::{framed, intro_of, pipes};
use crate::filing;
use std::collections::BTreeMap;

pub struct Entry {
    pub file: String,
    pub date: String,
    pub line: String,
    pub messages: Option<usize>,
}

pub struct Spec<'a> {
    pub folder: &'a str,
    pub title: &'a str,
    pub line_head: &'a str,
    pub noun: &'a str,
    pub note: &'a str,
}

type Group<'a> = BTreeMap<String, Vec<&'a Entry>>;

fn grouped<'a>(entries: &[&'a Entry], key: impl Fn(&Entry) -> String) -> Group<'a> {
    let mut found: Group = BTreeMap::new();
    for e in entries {
        found.entry(key(e)).or_default().push(e);
    }
    found
}

fn cells(items: &[&Entry], noun: &str) -> String {
    let n = items.len();
    let counted = format!("{n} {noun}{}", if n == 1 { "" } else { "s" });
    match items.iter().map(|e| e.messages).sum::<Option<usize>>() {
        Some(m) => format!("{counted} | {m}"),
        None => counted,
    }
}

fn head(first: &str, all: &[&Entry], noun: &str) -> String {
    let mut plural = format!("{noun}s");
    plural[..1].make_ascii_uppercase();
    if all.iter().all(|e| e.messages.is_some()) {
        format!("| {first} | {plural} | Messages |\n|---|---|---|\n")
    } else {
        format!("| {first} | {plural} |\n|---|---|\n")
    }
}

fn page(ctx: &Ctx, spec: &Spec, at: (String, &str), table: &str) -> (String, String) {
    let (path, heading) = at;
    let read = ctx.read(&path);
    let intro = if read.is_empty() {
        format!("# {} — {heading}", spec.title)
    } else {
        intro_of(&read, None)
    };
    (path, framed(&intro, spec.note, table.trim_end()))
}

fn in_day_folder(e: &Entry) -> bool {
    e.file.contains('/')
}

fn month_page(ctx: &Ctx, spec: &Spec, month: &str, mine: &[&Entry]) -> (String, String) {
    let mut table = head("Day", mine, spec.noun);
    for (day, items) in grouped(mine, |e| e.date.clone()) {
        let folder = &day[8..10];
        let foldered = items.iter().any(|e| in_day_folder(e));
        let name = if foldered {
            format!("[{day}]({folder}/README.md)")
        } else {
            day.clone()
        };
        table.push_str(&format!("| {name} | {} |\n", cells(&items, spec.noun)));
    }
    let room = filing::month_room(&ctx.repo.settings.filing);
    let mut sorted = mine.to_vec();
    if sorted.len() > room {
        sorted.retain(|e| !in_day_folder(e));
    }
    if !sorted.is_empty() {
        table.push_str(&format!("\n| File | {} |\n|---|---|\n", spec.line_head));
    }
    sorted.sort_by(|a, b| (&a.date, &a.file).cmp(&(&b.date, &b.file)));
    for e in sorted {
        table.push_str(&format!("| [{0}]({0}) | {1} |\n", e.file, pipes(&e.line)));
    }
    let path = format!("{}/{}/README.md", spec.folder, month.replace('-', "/"));
    page(ctx, spec, (path, month), &table)
}

fn day_page(ctx: &Ctx, spec: &Spec, day: &str, mine: &[&Entry]) -> (String, String) {
    let mut table = format!("| File | {} |\n|---|---|\n", spec.line_head);
    for e in mine {
        let name = e.file.rsplit('/').next().unwrap_or(&e.file);
        table.push_str(&format!("| [{name}]({name}) | {} |\n", pipes(&e.line)));
    }
    let path = format!("{}/{}/README.md", spec.folder, day.replace('-', "/"));
    page(ctx, spec, (path, day), &table)
}

fn year_page(ctx: &Ctx, spec: &Spec, year: &str, mine: &[&Entry]) -> (String, String) {
    let mut table = head("Month", mine, spec.noun);
    for (month, items) in grouped(mine, |e| e.date[5..7].to_owned()) {
        let link = format!("[{year}-{month}]({month}/README.md)");
        table.push_str(&format!("| {link} | {} |\n", cells(&items, spec.noun)));
    }
    let path = format!("{}/{year}/README.md", spec.folder);
    page(ctx, spec, (path, year), &table)
}

fn root_page(ctx: &Ctx, spec: &Spec, all: &[&Entry]) -> (String, String) {
    let mut table = head("Year", all, spec.noun);
    for (year, items) in grouped(all, |e| e.date[..4].to_owned()).iter().rev() {
        table.push_str(&format!(
            "| [{year}]({year}/README.md) | {} |\n",
            cells(items, spec.noun)
        ));
    }
    let path = format!("{}/README.md", spec.folder);
    page(ctx, spec, (path, "every year"), &table)
}

pub fn lists(ctx: &Ctx, spec: &Spec, all: &[Entry]) -> Vec<(String, String)> {
    let every: Vec<&Entry> = all.iter().collect();
    let mut found = vec![root_page(ctx, spec, &every)];
    for (year, items) in grouped(&every, |e| e.date[..4].to_owned()) {
        found.push(year_page(ctx, spec, &year, &items));
    }
    for (month, items) in grouped(&every, |e| e.date[..7].to_owned()) {
        found.push(month_page(ctx, spec, &month, &items));
    }
    let days: Vec<&Entry> = every.iter().copied().filter(|e| in_day_folder(e)).collect();
    for (day, items) in grouped(&days, |e| e.date.clone()) {
        found.push(day_page(ctx, spec, &day, &items));
    }
    found
}
