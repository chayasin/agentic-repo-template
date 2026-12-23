use super::items::Item;
use std::path::Path;

const CARRIED: [&str; 6] = [
    "Lesson",
    "Evidence",
    "Retro",
    "Owner-Approved",
    "Renumber",
    "Tree-Move",
];
const ACTIONS: [&str; 3] = ["added", "changed", "removed"];

fn value_of<'a>(line: &'a str, label: &str) -> Option<&'a str> {
    line.strip_prefix(label)?.strip_prefix(": ")
}

pub fn carried(messages: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for line in messages.lines() {
        let line = line.trim_end();
        let wanted = CARRIED.iter().any(|l| value_of(line, l).is_some());
        if wanted && !found.iter().any(|f| f == line) {
            found.push(line.to_owned());
        }
    }
    found
}

pub fn warnings_line(rules: &[(String, usize)]) -> String {
    if rules.is_empty() {
        return "Check-Warnings: none".into();
    }
    let parts: Vec<String> = rules.iter().map(|(r, n)| format!("{r}={n}")).collect();
    format!("Check-Warnings: {}", parts.join(", "))
}

fn scalar(key: &str, value: &str) -> Item {
    Item::new(key, -1, value)
}

fn list(key: &str, value: &str, start: usize) -> Vec<Item> {
    value
        .split(", ")
        .enumerate()
        .map(|(i, v)| Item::new(key, (start + i) as i64, v))
        .collect()
}

fn warnings(value: &str) -> Option<Vec<Item>> {
    if value == "none" {
        return Some(vec![scalar("warnings", "0")]);
    }
    let mut rows = Vec::new();
    let mut total = 0;
    for (i, part) in value.split(", ").enumerate() {
        let (rule, count) = part.split_once('=')?;
        let count: usize = count.parse().ok().filter(|n| *n > 0)?;
        total += count;
        rows.push(Item::new("checkWarnings.rule", i as i64, rule));
        rows.push(Item::new(
            "checkWarnings.count",
            i as i64,
            &count.to_string(),
        ));
    }
    rows.push(scalar("warnings", &total.to_string()));
    Some(rows)
}

fn lesson(value: &str, idx: usize) -> Option<Vec<Item>> {
    let (id, action) = value.split_once(' ')?;
    let ok = id.starts_with("lesson-") && ACTIONS.contains(&action);
    ok.then(|| {
        vec![
            Item::new("lessons.id", idx as i64, id),
            Item::new("lessons.action", idx as i64, action),
        ]
    })
}

#[derive(Default)]
struct Counters {
    lessons: usize,
    approved: usize,
    renumber: usize,
}

fn one(line: &str, at: &mut Counters) -> Vec<Item> {
    let single = [
        ("Task", "task"),
        ("Retro", "retro"),
        ("Tree-Move", "treeMove"),
    ];
    for (label, key) in single {
        if let Some(v) = value_of(line, label) {
            return vec![scalar(key, v)];
        }
    }
    if let Some(v) = value_of(line, "Check-Warnings") {
        return warnings(v).unwrap_or_default();
    }
    if let Some(v) = value_of(line, "Evidence") {
        return list("evidence", v, 0);
    }
    if let Some(v) = value_of(line, "Lesson") {
        at.lessons += 1;
        return lesson(v, at.lessons - 1).unwrap_or_default();
    }
    let counted = [
        ("Owner-Approved", "ownerApproved"),
        ("Renumber", "renumber"),
    ];
    for (label, key) in counted {
        if let Some(v) = value_of(line, label) {
            let n = if key == "renumber" {
                &mut at.renumber
            } else {
                &mut at.approved
            };
            *n += 1;
            return vec![Item::new(key, (*n - 1) as i64, v)];
        }
    }
    Vec::new()
}

pub fn parse(message: &str) -> Vec<Item> {
    let mut lines = message.lines().skip(1).map(str::trim_end);
    if !lines.clone().any(|l| value_of(l, "Task").is_some()) {
        return Vec::new();
    }
    let mut at = Counters::default();
    lines.by_ref().flat_map(|l| one(l, &mut at)).collect()
}

pub fn message(task: (&str, &str), branch_messages: &str) -> String {
    let (id, title) = task;
    let mut text = format!("{id} {title}\n\nTask: {id}");
    for line in carried(branch_messages) {
        text.push('\n');
        text.push_str(&line);
    }
    text
}

fn warnings_in(tree: &Path, message: &str) -> Result<Vec<(String, usize)>, String> {
    let session = crate::refresh(tree)?;
    let repo = crate::check::Repo::new(&session.db, &session.settings, &session.tree, tree);
    let problems = crate::check::run(&repo, message).map_err(|e| e.to_string())?;
    Ok(crate::check::warnings(&repo, &problems))
}

pub fn with_warnings(tree: &Path, message: &str) -> Result<String, String> {
    let line = warnings_line(&warnings_in(tree, message)?);
    let mut lines: Vec<&str> = message.lines().collect();
    let at = lines
        .iter()
        .position(|l| l.starts_with("Task: "))
        .map_or(lines.len(), |i| i + 1);
    lines.insert(at, &line);
    Ok(lines.join("\n"))
}
