use super::Ctx;
use super::text::{framed, intro_of, pipes};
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

fn cells(items: &[&Entry]) -> String {
    let n = items.len();
    let sessions = format!("{n} session{}", if n == 1 { "" } else { "s" });
    match items.iter().map(|e| e.messages).sum::<Option<usize>>() {
        Some(m) => format!("{sessions} | {m}"),
        None => sessions,
    }
}

fn head(first: &str, all: &[&Entry]) -> String {
    if all.iter().all(|e| e.messages.is_some()) {
        format!("| {first} | Sessions | Messages |\n|---|---|---|\n")
    } else {
        format!("| {first} | Sessions |\n|---|---|\n")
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

fn month_page(ctx: &Ctx, spec: &Spec, month: &str, mine: &[&Entry]) -> (String, String) {
    let mut table = head("Day", mine);
    for (day, items) in grouped(mine, |e| e.date.clone()) {
        table.push_str(&format!("| {day} | {} |\n", cells(&items)));
    }
    table.push_str(&format!("\n| File | {} |\n|---|---|\n", spec.line_head));
    let mut sorted = mine.to_vec();
    sorted.sort_by(|a, b| (&a.date, &a.file).cmp(&(&b.date, &b.file)));
    for e in sorted {
        table.push_str(&format!("| [{0}]({0}) | {1} |\n", e.file, pipes(&e.line)));
    }
    let path = format!("{}/{}/README.md", spec.folder, month.replace('-', "/"));
    page(ctx, spec, (path, month), &table)
}

fn year_page(ctx: &Ctx, spec: &Spec, year: &str, mine: &[&Entry]) -> (String, String) {
    let mut table = head("Month", mine);
    for (month, items) in grouped(mine, |e| e.date[5..7].to_owned()) {
        let link = format!("[{year}-{month}]({month}/README.md)");
        table.push_str(&format!("| {link} | {} |\n", cells(&items)));
    }
    let path = format!("{}/{year}/README.md", spec.folder);
    page(ctx, spec, (path, year), &table)
}

fn root_page(ctx: &Ctx, spec: &Spec, all: &[&Entry]) -> (String, String) {
    let mut table = head("Year", all);
    for (year, items) in grouped(all, |e| e.date[..4].to_owned()).iter().rev() {
        table.push_str(&format!(
            "| [{year}]({year}/README.md) | {} |\n",
            cells(items)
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
    found
}
