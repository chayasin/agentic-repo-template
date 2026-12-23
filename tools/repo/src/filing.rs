use crate::settings::Filing;
use regex::Regex;
use std::path::Path;
use std::sync::{LazyLock, Mutex};

pub mod adr;

struct Learned {
    words: Vec<String>,
    file: Regex,
}

static LEARNED: Mutex<Option<Learned>> = Mutex::new(None);

#[cfg(test)]
fn first() -> Vec<String> {
    let standard = [
        "d", "b", "l", "q", "rq", "design", "build", "later", "question", "req", "feat", "fix",
        "goal", "msg",
    ];
    standard.map(String::from).to_vec()
}

#[cfg(not(test))]
fn first() -> Vec<String> {
    Vec::new()
}

fn standard() -> Option<Learned> {
    let words = first();
    (!words.is_empty()).then(|| compile(words))
}

fn alternation(words: &[String]) -> String {
    let escaped: Vec<String> = words.iter().map(|w| regex::escape(w)).collect();
    escaped.join("|")
}

fn compile(words: Vec<String>) -> Learned {
    let pattern = format!(r"^({})-(\d+)-[a-z0-9-]+\.md$", alternation(&words));
    Learned {
        file: Regex::new(&pattern).expect("re"),
        words,
    }
}

pub fn learn(words: Vec<String>) {
    let mut held = LEARNED.lock().unwrap_or_else(|e| e.into_inner());
    let mut all = held.take().map_or_else(first, |l| l.words);
    all.extend(words);
    all.sort();
    all.dedup();
    *held = Some(compile(all));
}

fn learned<T>(use_it: impl FnOnce(&Learned) -> T) -> T {
    let mut held = LEARNED.lock().unwrap_or_else(|e| e.into_inner());
    if held.is_none() {
        *held = standard();
    }
    use_it(require(&held))
}

fn require(held: &Option<Learned>) -> &Learned {
    let Some(found) = held.as_ref() else {
        panic!("the ID words were never learned: Settings::read comes before any filing");
    };
    found
}

pub fn word_pattern() -> String {
    learned(|l| format!("(?:{})", alternation(&l.words)))
}

pub fn file() -> Regex {
    learned(|l| l.file.clone())
}

pub fn base(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

pub fn parts(path: &str) -> Option<(String, u64)> {
    let c = file().captures(base(path))?;
    Some((c[1].to_owned(), c[2].parse().ok()?))
}

static TASK_FILE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([a-z][a-z0-9]*)-(\d+)-[a-z0-9-]+\.md$").expect("re"));

pub fn task_parts(path: &str) -> Option<(String, u64)> {
    if !path.contains('/') {
        return None;
    }
    let c = TASK_FILE.captures(base(path))?;
    Some((c[1].to_owned(), c[2].parse().ok()?))
}

pub fn task_files_under(root: &Path, dir: &str) -> Vec<String> {
    let mut found = files_where(root, dir, &TASK_FILE);
    found.retain(|rel| rel.contains('/'));
    found
}

pub fn number(path: &str) -> Option<u64> {
    parts(path).map(|(_, n)| n)
}

pub fn id_of(word: &str, number: u64) -> String {
    if word.len() == 1 {
        format!("{}-{number}", word.to_uppercase())
    } else {
        format!("{word}-{number}")
    }
}

fn days_left(date: &str) -> usize {
    let part = |r: std::ops::Range<usize>| date.get(r).and_then(|t| t.parse::<usize>().ok());
    let (year, month, day) = (part(0..4), part(5..7), part(8..10));
    let (year, month, day) = (year.unwrap_or(0), month.unwrap_or(1), day.unwrap_or(1));
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days: usize = match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    days.saturating_sub(day)
}

const MAP_FRAME: usize = 45;

pub fn month_room(f: &Filing) -> usize {
    f.max_entries.min(f.page_lines.saturating_sub(MAP_FRAME))
}

pub fn dated_dir(root: &Path, f: &Filing, place: &str, date: &str) -> String {
    let month = format!("{place}/{}/{}", &date[..4], &date[5..7]);
    let day = format!("{month}/{}", &date[8..10]);
    let entries = std::fs::read_dir(root.join(&month)).map_or(0, Iterator::count);
    let needed = entries + days_left(date) + 2;
    if root.join(&day).is_dir() || needed > month_room(f) {
        day
    } else {
        month
    }
}

pub fn filed_rel(folder: &str, date: &str, path: &str) -> Option<String> {
    let month = format!("{folder}/{}/{}/", date.get(..4)?, date.get(5..7)?);
    let rest = path.strip_prefix(&month)?;
    let name = base(rest);
    let day = format!("{}/{name}", date.get(8..10)?);
    (rest == name || rest == day).then(|| rest.to_owned())
}

pub fn path_for(root: &Path, f: &Filing, place: &str, (date, name): (&str, &str)) -> String {
    format!("{}/{name}", dated_dir(root, f, place, date))
}

pub fn files_under(root: &Path, dir: &str) -> Vec<String> {
    files_where(root, dir, &file())
}

pub fn files_where(root: &Path, dir: &str, pattern: &Regex) -> Vec<String> {
    let mut found = Vec::new();
    collect(&root.join(dir), "", pattern, &mut found);
    found.sort();
    found
}

fn collect(dir: &Path, prefix: &str, pattern: &Regex, found: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        let rel = format!("{prefix}{name}");
        if entry.path().is_dir() {
            collect(&entry.path(), &format!("{rel}/"), pattern, found);
        } else if pattern.is_match(&name) {
            found.push(rel);
        }
    }
}

#[cfg(test)]
mod tests;
