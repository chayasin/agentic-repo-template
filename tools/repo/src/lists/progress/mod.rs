mod build;
pub mod markdown;
mod report;
mod shape;
mod text;
mod timeline;

use super::Ctx;
use super::adrs::adrs;
use super::questions::questions;
use super::tasks::{Task, tasks};
use crate::check::Repo;
use report::{Due, Owner, Report, Timeline};
use shape::Forest;
use std::path::Path;
pub use timeline::days_of;
use timeline::{forecast, per_day};

fn owner(ctx: &Ctx) -> rusqlite::Result<Vec<Owner>> {
    let mut found = Vec::new();
    let mut open = questions(ctx.repo.db, ctx.place(|p| &p.questions))?;
    open.retain(|q| q.state == "open");
    open.sort_by_key(|q| q.number);
    for q in open {
        found.push(Owner {
            id: q.id,
            kind: "question".into(),
            title: q.title,
        });
    }
    for a in adrs(ctx.repo.db, ctx.place(|p| &p.adrs))? {
        if a.status == "proposed" {
            found.push(Owner {
                id: a.id,
                kind: "adr".into(),
                title: a.title,
            });
        }
    }
    Ok(found)
}

fn timeline(scope: &build::Scope, leaves: &[&Task], today: i64) -> Timeline {
    let mut due = Vec::new();
    for m in &scope.milestones {
        let Some(date) = m.due.clone() else { continue };
        let mine: Vec<&Task> = leaves
            .iter()
            .filter(|t| t.milestone == m.id)
            .copied()
            .collect();
        let f = forecast(&mine, today);
        let late = f.date.as_deref().and_then(days_of).zip(days_of(&date));
        due.push(Due {
            milestone: m.id.clone(),
            due: date,
            days_late: late.map(|(at, by)| at - by),
            forecast: f.date,
            left: f.left,
        });
    }
    Timeline {
        from: crate::record::date_of(today - timeline::WINDOW + 1),
        per_day: per_day(leaves, today),
        forecast: forecast(leaves, today),
        due,
    }
}

pub fn report(ctx: &Ctx, all: &[Task], arg: Option<&str>) -> Result<Report, String> {
    let forest = Forest::new(all);
    let settings = &ctx.repo.settings.tasks.milestones;
    let scope = build::scope(settings, &forest, arg)?;
    let nodes: Vec<&Task> = scope
        .roots
        .iter()
        .flat_map(|r| forest.walk(r))
        .map(|(_, t)| t)
        .collect();
    let leaves = forest.leaves(&scope.roots);
    let today_text = crate::record::today();
    let today = days_of(&today_text).unwrap_or(0);
    let (tree, hidden) = if arg.is_none() {
        (build::goal_tree(&forest, &scope), 0)
    } else {
        build::subtree(&forest, &scope)
    };
    let waits = if arg.is_none() {
        owner(ctx).map_err(|e| e.to_string())?
    } else {
        Vec::new()
    };
    Ok(Report {
        today: today_text,
        milestones: scope
            .milestones
            .iter()
            .map(|m| build::milestone_row(m, all, &leaves))
            .collect(),
        tree,
        hidden,
        flight: build::flight(&forest, &nodes, today),
        blocked: build::blocked(all, &nodes),
        owner: waits,
        timeline: timeline(&scope, &leaves, today),
        scope: scope.label,
    })
}

pub fn command(session: &crate::Session, args: &[String]) -> Result<bool, String> {
    let mut json = false;
    let mut id = None;
    for arg in args {
        match arg.as_str() {
            "--json" => json = true,
            flag if flag.starts_with("--") => {
                return Err(format!(
                    "unknown flag {flag}; usage: progress [ID] [--json]"
                ));
            }
            _ if id.is_none() => id = Some(arg.as_str()),
            _ => return Err("usage: progress [milestone or task ID] [--json]".into()),
        }
    }
    let stored = match id {
        Some(raw) => session.ids.stored(&session.db, raw)?,
        None => None,
    };
    let stored = stored.filter(|r| r.path.starts_with("records/tasks/"));
    let id = stored.as_ref().map(|r| r.id.as_str()).or(id);
    let root = Path::new(".");
    let repo = Repo::new(&session.db, &session.settings, &session.tree, root);
    let ctx = Ctx { repo: &repo, root };
    let all = tasks(&ctx).map_err(|e| e.to_string())?;
    let made = report(&ctx, &all, id)?;
    if json {
        println!(
            "{}",
            serde_json::to_string(&made).map_err(|e| e.to_string())?
        );
    } else {
        print!("{}", text::render(&made));
    }
    Ok(true)
}
