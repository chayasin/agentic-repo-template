use super::names::{Branch, parse};
use super::{Ctx, git, records};
use std::collections::HashMap;

const DAY: i64 = 86_400;
const HOUR: i64 = 3_600;

pub struct Row {
    pub name: String,
    pub kind: &'static str,
    pub task: String,
    pub age_days: i64,
    pub approved: bool,
    pub flags: Vec<String>,
}

fn base_of(branch: &Branch, main: &str) -> String {
    match branch {
        Branch::Hotfix { line, .. } => format!("release/{line}"),
        _ => main.to_owned(),
    }
}

fn age_days(ctx: &Ctx, name: &str, base: &str, now: i64) -> i64 {
    let range = format!("{base}..{name}");
    let times = git::text(&ctx.root, &["log", "--format=%ct", &range]);
    let first: i64 = times
        .lines()
        .last()
        .and_then(|t| t.parse().ok())
        .unwrap_or(0);
    if first > 0 { (now - first) / DAY } else { 0 }
}

pub struct Limits {
    pub max_age: i64,
    pub stale_hours: i64,
}

pub fn flags_of(
    branch: &Branch,
    ages: (i64, i64),
    limits: &Limits,
    state: Option<&str>,
) -> Vec<String> {
    let (age, idle_hours) = ages;
    let max_age = limits.max_age;
    let mut flags = Vec::new();
    if *branch == Branch::Other {
        flags.push("not in the branch convention".to_owned());
    }
    if branch.id().is_some() && age > max_age {
        flags.push(format!(
            "older than {max_age} day(s): land it or cut it smaller"
        ));
    }
    if let Some(id) = branch.id().filter(|_| state.is_none()) {
        flags.push(format!("no task {id}"));
    }
    if state == Some("claimed") && idle_hours >= limits.stale_hours {
        flags.push(format!(
            "claimed, no commit for {idle_hours} h: just abandon it if its agent is dead"
        ));
    }
    if let Some(s) = state.filter(|s| ["done", "dropped"].contains(s)) {
        flags.push(format!("its task is {s}: delete the branch"));
    }
    flags
}

fn last_time(ctx: &Ctx, args: &[&str]) -> Option<i64> {
    let mut all = vec!["log", "-1", "--format=%ct"];
    all.extend(args);
    git::text(&ctx.root, &all).parse().ok()
}

fn idle_hours(ctx: &Ctx, name: &str, id: Option<&str>, now: i64) -> i64 {
    let tip = last_time(ctx, &[name]);
    let claim = id.and_then(|id| {
        let pattern = format!("^records: {id} (opened and )?claimed$");
        last_time(
            ctx,
            &[&ctx.settings.branches.main, "--grep", &pattern, "-E"],
        )
    });
    let last = tip.max(claim).unwrap_or(now);
    (now - last).max(0) / HOUR
}

pub fn report(ctx: &Ctx, now: i64) -> Result<Vec<Row>, String> {
    let settings = &ctx.settings.branches;
    let states: HashMap<String, String> = records::tasks(ctx)
        .into_iter()
        .map(|t| (t.id, t.state))
        .collect();
    let known = super::names::Known::of(ctx);
    let mut rows = Vec::new();
    for name in git::local_branches(&ctx.root)? {
        let branch = parse(&name, &known);
        let base = base_of(&branch, &settings.main);
        let age = if branch == Branch::Main {
            0
        } else {
            age_days(ctx, &name, &base, now)
        };
        let state = branch
            .id()
            .and_then(|id| states.get(id))
            .map(String::as_str);
        let limits = Limits {
            max_age: settings.max_age_days,
            stale_hours: settings.stale_hours,
        };
        let idle = idle_hours(ctx, &name, branch.id(), now);
        let flags = flags_of(&branch, (age, idle), &limits, state);
        let task = branch.id().unwrap_or("").to_owned();
        let approved = branch.id().is_some() && super::review::approved(ctx, &name);
        rows.push(Row {
            name,
            kind: branch.kind(),
            task,
            age_days: age,
            approved,
            flags,
        });
    }
    Ok(rows)
}
