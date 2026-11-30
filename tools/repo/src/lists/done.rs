use super::milestones::{NOTE, arrow, intro};
use super::pages::{Group, paged};
use super::tasks::{Task, by_number, is_open};
use super::text::{framed, relative};
use super::{Ctx, Lists};
use std::collections::BTreeMap;

fn day_line(ctx: &Ctx, t: &Task, dir: &str) -> String {
    let link = relative(dir, &format!("{}/{}", ctx.place(|p| &p.tasks), t.file));
    let entry = format!("**[{}]({link})** {}", t.id, t.title);
    if t.state == "dropped" {
        format!("- ~~{entry}~~ dropped")
    } else {
        format!("- [x] {entry}{}", arrow(ctx, t, dir))
    }
}

fn by_day(all: &[Task]) -> BTreeMap<String, Vec<&Task>> {
    let mut days: BTreeMap<String, Vec<&Task>> = BTreeMap::new();
    for t in all.iter().filter(|t| !is_open(t) && t.done.len() == 10) {
        days.entry(t.done.clone()).or_default().push(t);
    }
    for tasks in days.values_mut() {
        tasks.sort_by(|a, b| b.number.cmp(&a.number).then(by_number(a, b)));
    }
    days
}

fn map(title: &str, lines: &[String]) -> String {
    framed(&format!("# {title}"), NOTE, &lines.join("\n"))
}

fn day_pages(ctx: &Ctx, day: &str, tasks: &[&Task]) -> Lists {
    let (year, month) = (&day[..4], &day[5..7]);
    let dir = format!("{}/done/{year}/{month}", ctx.place(|p| &p.tasks));
    let lines = tasks.iter().map(|t| day_line(ctx, t, &dir)).collect();
    let groups = [Group {
        heading: String::new(),
        lines,
    }];
    let limit = ctx.repo.settings.filing.page_lines;
    paged(
        &format!("{dir}/{day}.md"),
        (&format!("# Done on {day}"), NOTE),
        &groups,
        limit,
    )
}

fn month_of(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(d, _)| d)
}

fn file_line(path: &str, count: Option<usize>) -> String {
    let name = path.rsplit('/').next().unwrap_or(path);
    match count {
        Some(n) => format!("- [{}]({name}) — {n} done", name.trim_end_matches(".md")),
        None => format!("- [{name}]({name})"),
    }
}

type Years = BTreeMap<String, BTreeMap<String, usize>>;

fn day_lists(ctx: &Ctx, all: &[Task], folder: &str) -> (Lists, Years) {
    let mut found = Lists::new();
    let mut months: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut years = Years::new();
    for (day, tasks) in by_day(all).into_iter().rev() {
        let pages = day_pages(ctx, &day, tasks.as_slice());
        for (i, (path, text)) in pages.into_iter().enumerate() {
            let count = (i == 0).then_some(tasks.len());
            let line = file_line(&path, count);
            months
                .entry(month_of(&path).to_owned())
                .or_default()
                .push(line);
            found.push((path, text));
        }
        let year = years.entry(day[..4].to_owned()).or_default();
        *year.entry(day[..7].to_owned()).or_default() += tasks.len();
    }
    for (dir, lines) in months {
        let name = dir
            .trim_start_matches(&format!("{folder}/"))
            .replace('/', "-");
        found.push((
            format!("{dir}/README.md"),
            map(&format!("Done in {name}"), &lines),
        ));
    }
    (found, years)
}

fn year_maps(folder: &str, years: &Years) -> Lists {
    years
        .iter()
        .map(|(year, counted)| {
            let lines: Vec<String> = counted
                .iter()
                .rev()
                .map(|(m, n)| format!("- [{m}]({}/README.md) — {n} done", &m[5..]))
                .collect();
            let title = format!("Done in {year}");
            (format!("{folder}/{year}/README.md"), map(&title, &lines))
        })
        .collect()
}

fn top_map(ctx: &Ctx, folder: &str, years: &Years) -> (String, String) {
    let lines: Vec<String> = years
        .iter()
        .rev()
        .map(|(y, c)| {
            format!(
                "- [{y}]({y}/README.md) — {} done",
                c.values().sum::<usize>()
            )
        })
        .collect();
    let top = intro(ctx, "done/README.md");
    let top = if top.is_empty() {
        "# Done tasks\n\nFinished tasks by day, newest first.".to_owned()
    } else {
        top
    };
    (
        format!("{folder}/README.md"),
        framed(&top, NOTE, &lines.join("\n")),
    )
}

pub fn lists(ctx: &Ctx, all: &[Task]) -> Lists {
    let folder = format!("{}/done", ctx.place(|p| &p.tasks));
    let (mut found, years) = day_lists(ctx, all, &folder);
    if years.is_empty() {
        return found;
    }
    found.extend(year_maps(&folder, &years));
    found.push(top_map(ctx, &folder, &years));
    found
}
